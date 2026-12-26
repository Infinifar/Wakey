import Foundation

struct Computer: Codable {
    var id = "desk"
    var listen = ""
    var allow = ["lock"]
}

struct Device: Codable {
    var id: String
    var mac = ""
    var destination = ""
    var control: String?
}

struct ServiceState: Decodable, Equatable {
    var endpoint: String?
    var error: String?
    var active: Bool { endpoint != nil }
}

struct Reply: Decodable {
    var error: String?
    var computer: Computer?
    var devices: [Device]?
    var hasKey: Bool?
    var hasToken: Bool?
    var agentError: String?
    var bridgeError: String?
    var agent: ServiceState?
    var bridge: ServiceState?
    var secret: String?
    var resumeAgent: Bool?
    var resumeBridge: Bool?
    var live: Bool?
}

struct Request: Encodable {
    let op: String
    var directory: String?
    var computer: Computer?
    var devices: [Device]?
    var start: Bool?
    var simulate: Bool?
    var device: Device?
    var agent: Bool?
    var bridge: Bool?
    var live: Bool?

    func send() -> Reply {
        do {
            let input = String(decoding: try JSONEncoder().encode(self), as: UTF8.self)
            // Copy the borrowed response before leaving the calling thread.
            let text = input.withCString { String(cString: wakey_request($0)) }
            return try JSONDecoder().decode(Reply.self, from: Data(text.utf8))
        } catch {
            return Reply(error: error.localizedDescription)
        }
    }
}
