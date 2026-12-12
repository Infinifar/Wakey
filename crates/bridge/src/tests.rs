use super::*;
use axum::{body::Body, http::Request};
use tokio::time::timeout;
use tower::ServiceExt;

fn entry(destination: &str) -> String {
    json!({"id":"desk","mac":"02:ab:cd:ef:01:23","destination":destination}).to_string()
}

#[test]
fn rejects_bad_config_before_listening() {
    let item = entry("192.168.1.255:9");
    let secret = "ab".repeat(32);
    let valid = format!("[{item}]");
    assert!(Config::parse(&valid, &format!("{secret}\n")).is_ok());
    assert!(Config::parse(&valid, "short").is_err());
    assert!(Config::parse(&valid, &"x".repeat(64)).is_err());
    for input in [
        "[]".into(),
        format!("[{item},{item}]"),
        valid.replace("desk", "a/b"),
        valid.replace("02:ab", "zz:ab"),
        valid.replace(":9", ":0"),
        valid.replace("192.168.1.255", "example.org"),
        valid.replace("destination", "dest"),
    ] {
        assert!(Config::parse(&input, &secret).is_err(), "{input}");
    }
}

fn request(id: &str, token: Option<&str>) -> Request<Body> {
    let mut req = Request::post(format!("/v1/devices/{id}/wake"));
    if let Some(value) = token {
        req = req.header(AUTHORIZATION, value);
    }
    req.body(Body::empty()).unwrap()
}

#[tokio::test]
async fn only_one_authorized_send_reaches_the_wire() {
    let listener = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let device = entry(&listener.local_addr().unwrap().to_string());
    let secret = "ba".repeat(32);
    let auth = format!("Bearer {secret}");
    let app = router(Config::parse(&format!("[{device}]"), &secret).unwrap());
    for (id, token, expected) in [
        ("desk", None, StatusCode::UNAUTHORIZED),
        ("other", Some("Bearer wrong"), StatusCode::UNAUTHORIZED),
        ("other", Some(auth.as_str()), StatusCode::NOT_FOUND),
    ] {
        assert_eq!(
            app.clone()
                .oneshot(request(id, token))
                .await
                .unwrap()
                .status(),
            expected
        );
    }
    let mut buf = [0; 128];
    assert!(
        timeout(Duration::from_millis(50), listener.recv(&mut buf))
            .await
            .is_err()
    );

    let wake = || app.clone().oneshot(request("desk", Some(&auth)));
    let (first, second) = tokio::join!(wake(), wake());
    let mut statuses = [first.unwrap().status(), second.unwrap().status()];
    statuses.sort();
    assert_eq!(
        statuses,
        [StatusCode::NO_CONTENT, StatusCode::TOO_MANY_REQUESTS]
    );
    let len = timeout(Duration::from_secs(1), listener.recv(&mut buf))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(len, 102);
    assert_eq!(&buf[..6], &[255; 6]);
    assert_eq!(&buf[6..len], [2, 171, 205, 239, 1, 35].repeat(16));
    assert!(
        timeout(Duration::from_millis(50), listener.recv(&mut buf))
            .await
            .is_err()
    );
}
