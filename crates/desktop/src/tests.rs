use crate::{
    config::{self, Computer, Device, KEY, TOKEN},
    service::{Role, Service},
};
use std::{
    fs,
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream, UdpSocket},
    time::Duration,
};

fn started(role: Role) -> (Service, SocketAddr) {
    let mut service = Service::start(role).unwrap();
    for _ in 0..200 {
        service.poll().unwrap();
        if let Some(addr) = service.endpoint {
            return (service, addr);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("Service did not become ready");
}

fn post(addr: SocketAddr, route: &str, token: &str, body: &str) -> u16 {
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(2)).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    write!(s,"POST /v1/devices/desk/{route} HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {token}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap();
    let mut response = String::new();
    s.read_to_string(&mut response).unwrap();
    response.split_whitespace().nth(1).unwrap().parse().unwrap()
}

#[test]
fn portable_dual_service_round_trip() {
    let dir = std::env::temp_dir().join(format!("wakey-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    assert!(Role::resume_agent(&dir).is_err());
    assert!(Role::resume_bridge(&dir).is_err());
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
    let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = tcp.local_addr().unwrap();
    let pc = Computer {
        id: "desk".into(),
        listen: addr.to_string(),
        allow: vec!["lock".into()],
    };
    let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
    udp.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let devices = vec![Device {
        id: pc.id.clone(),
        mac: "02:ab:cd:ef:01:23".into(),
        destination: udp.local_addr().unwrap().to_string(),
        control: pc.listen.clone(),
    }];
    let (_, key) = config::save_computer(&dir, &pc).unwrap();
    let cfg = config::save_devices(&dir, &devices).unwrap();
    let secret = config::secret(&dir, KEY).unwrap();
    let token = config::secret(&dir, TOKEN).unwrap();
    assert_ne!(secret, token);
    let mut invalid = devices.clone();
    invalid[0].mac = "invalid".into();
    assert!(config::save_devices(&dir, &invalid).is_err());
    assert_eq!(config::devices(&dir).unwrap()[0].mac, devices[0].mac);
    assert_eq!(config::computer(&dir).unwrap().listen, pc.listen);
    let (_, again) = config::save_computer(&dir, &pc).unwrap();
    assert_eq!(key, again);
    drop(tcp);
    let resumed = Role::resume_agent(&dir).unwrap();
    assert!(matches!(resumed, Role::Agent(_, _, true)));
    assert!(
        matches!(Role::resume_bridge(&dir).unwrap(), Role::Bridge(_, a) if a.to_string() == "127.0.0.1:8787")
    );
    let (agent, bound) = started(resumed);
    assert_eq!(addr, bound);
    let (bridge, http) = started(Role::Bridge(cfg, ([127, 0, 0, 1], 0).into()));
    assert_eq!(post(http, "power/lock", &token, &secret), 200);
    drop(agent);
    assert!(TcpStream::connect_timeout(&addr, Duration::from_millis(500)).is_err());
    assert_eq!(post(http, "wake", "bad", ""), 401);
    assert_eq!(post(http, "wake", &token, ""), 204);
    let mut buf = [0; 128];
    assert_eq!(udp.recv(&mut buf).unwrap(), 102);
    assert_eq!(&buf[..6], &[255; 6]);
    drop(bridge);
    assert!(TcpStream::connect_timeout(&http, Duration::from_millis(500)).is_err());
    let (cfg, key) = config::save_computer(&dir, &pc).unwrap();
    let (agent, _) = started(Role::Agent(cfg, key, true));
    drop(agent);
    for name in [KEY, TOKEN, "agent.json", "devices.json"] {
        fs::remove_file(dir.join(name)).unwrap();
    }
    fs::remove_dir(dir).unwrap();
}
