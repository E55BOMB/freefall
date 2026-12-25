// Run from a fresh temporary directory. Pass the path to the matching freefall-linux binary.
use freefall_client_core::{
    Client, ClientConfig, fakes,
    protocol::Mode,
    runner::FAKE_TARGET,
    safety::Decision,
    transport::{Transport, mem_pair},
};
use freefall_linux::{CLIENT_NAME, monitor::ChannelMonitor, stopfile, user_monitor};
use std::{
    fs,
    path::Path,
    process::Command,
    thread::sleep,
    time::{Duration, Instant},
};

fn main() {
    let bin = std::env::args_os().nth(1).expect("path to freefall-linux");
    let home = Path::new("fixture");
    fs::create_dir(home).unwrap();
    let path = home.join(".freefall/stop");
    let (monitor, tx) = ChannelMonitor::new();
    stopfile::watch(path.clone(), false, tx).unwrap();
    let (wire, mut brain) = mem_pair();
    let created = r#"{"type":"session.created","id":"e","session":"s_1","ts":1.0,"data":{"session":"s_1","brain":"freefall/0.3"}}"#;
    brain.send_text(created.into()).unwrap();
    let mut cfg = ClientConfig::new(CLIENT_NAME);
    cfg.mode = Mode::Background;
    let mut client = Client::new(cfg, wire, fakes::backends(Some(FAKE_TARGET)).0);
    client.set_user_monitor(user_monitor(monitor));
    client.start(Duration::from_secs(1)).unwrap();
    assert_eq!(client.poll_user().unwrap(), Decision::Ignore);
    assert!(!client.stopped());
    println!("Background session running   |   fake backends, real watcher");
    sleep(Duration::from_millis(850));
    println!("$ mkdir fixture/.freefall/stop");
    fs::create_dir(&path).unwrap();
    println!("$ HOME=fixture freefall-linux stop");
    let status = Command::new(bin)
        .env("HOME", home)
        .arg("stop")
        .status()
        .unwrap();
    println!("Stop command exit code = {}", status.code().unwrap());
    assert!(!status.success());
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let decision = client.poll_user().unwrap();
        if client.stopped() || Instant::now() >= deadline {
            println!(
                "Client decision = {decision:?}    stopped = {}",
                client.stopped()
            );
            break;
        }
        sleep(Duration::from_millis(20));
    }
}
