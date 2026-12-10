// Diagnose: welche Controller sieht gilrs, und mit welchem Mapping?
fn main() {
    let mut g = gilrs::Gilrs::new().expect("gilrs");
    std::thread::sleep(std::time::Duration::from_millis(500));
    while g.next_event().is_some() {}
    let mut n = 0;
    for (id, p) in g.gamepads() {
        n += 1;
        println!(
            "#{id} name={:?} os_name={:?} connected={} vendor={:?} product={:?} mapping={:?} uuid={:x?}",
            p.name(), p.os_name(), p.is_connected(), p.vendor_id(), p.product_id(), p.mapping_source(), p.uuid()
        );
    }
    println!("{n} gamepad(s)");
    let secs: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0);
    let end = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    while std::time::Instant::now() < end {
        while let Some(ev) = g.next_event() {
            println!("{:?}", ev.event);
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}
