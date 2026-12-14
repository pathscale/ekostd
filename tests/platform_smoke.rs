use core::sync::atomic::{AtomicUsize, Ordering};
use core::time::Duration;

#[test]
fn clock_and_time_advance() {
    assert!(eko::clock::is_real());
    let t0 = eko::clock::now_ns();
    let i0 = eko::time::Instant::now();
    let c0 = eko::time::ThreadCpuInstant::now();
    eko::sleep_ms(15);
    let t1 = eko::clock::now_ns();
    assert!(t1 >= t0, "clock went backwards: {t0} -> {t1}");
    assert!(i0.elapsed() >= Duration::from_millis(5));
    let _ = c0.elapsed();
    let epoch = eko::time::epoch_secs();
    assert!(epoch > 1_700_000_000, "unexpected epoch_secs: {epoch}");
}

#[test]
fn thread_sync_and_tls() {
    static ONCE: eko::thread::OnceLock<u64> = eko::thread::OnceLock::new();
    let v = *ONCE.get_or_init(|| 42);
    assert_eq!(v, 42);

    let mutex = eko::thread::Mutex::new(0usize);
    let cond = eko::thread::Condvar::new();
    let pair = (&mutex, &cond);

    let tid_main = eko::thread::current_id();
    let h = eko::thread::spawn(move || {
        assert_ne!(eko::thread::current_id(), tid_main);
        99u32
    })
    .expect("spawn");
    assert_eq!(h.join().expect("join"), 99);

    let count = AtomicUsize::new(0);
    eko::thread::scope(|s| {
        s.spawn(|| {
            count.fetch_add(1, Ordering::Relaxed);
            let mut g = pair.0.lock();
            *g = 1;
            pair.1.notify_one();
        });
        let mut g = pair.0.lock();
        while *g == 0 {
            let (ng, timed_out) = pair.1.wait_timeout(g, Duration::from_secs(2));
            g = ng;
            assert!(!timed_out || *g != 0, "condvar timed out");
        }
    });
    assert_eq!(count.load(Ordering::Relaxed), 1);

    let rw = eko::thread::RwLock::new(10u32);
    assert_eq!(*rw.read(), 10);
    *rw.write() = 20;
    assert_eq!(*rw.read(), 20);

    static TLS: eko::thread::ThreadLocal<u32> = eko::thread::ThreadLocal::new();
    let got = TLS.with(|| 7, |v| {
        *v += 3;
        *v
    });
    assert_eq!(got, Some(10));

    static DROPS: AtomicUsize = AtomicUsize::new(0);
    struct DropCounter(u64);
    impl Drop for DropCounter {
        fn drop(&mut self) {
            assert_eq!(self.0, 0xCAFE_BABE);
            DROPS.fetch_add(1, Ordering::AcqRel);
        }
    }
    static TLS_DROP: eko::thread::ThreadLocal<DropCounter> = eko::thread::ThreadLocal::new();
    let h = eko::thread::spawn(|| {
        assert!(TLS_DROP.with(|| DropCounter(0xCAFE_BABE), |_| ()).is_some());
    })
    .expect("spawn tls drop thread");
    h.join().expect("join tls drop thread");
    assert_eq!(
        DROPS.load(Ordering::Acquire),
        1,
        "ThreadLocal destructor must run once when spawned thread exits"
    );

    static ZST_DROPS: AtomicUsize = AtomicUsize::new(0);
    struct ZstDrop;
    impl Drop for ZstDrop {
        fn drop(&mut self) {
            ZST_DROPS.fetch_add(1, Ordering::AcqRel);
        }
    }
    static TLS_ZST: eko::thread::ThreadLocal<ZstDrop> = eko::thread::ThreadLocal::new();
    let hz = eko::thread::spawn(|| {
        assert!(TLS_ZST.with(|| ZstDrop, |_| ()).is_some());
    })
    .expect("spawn zst tls thread");
    hz.join().expect("join zst tls thread");
    assert_eq!(
        ZST_DROPS.load(Ordering::Acquire),
        1,
        "ZST ThreadLocal destructor must run once without double-drop"
    );
}

#[test]
fn file_fs_env_and_mmap() {
    assert!(eko::proc::id() > 0);
    assert!(eko::proc::available_parallelism() >= 1);
    assert!(eko::env::current_dir().is_some());
    assert!(eko::env::current_exe().is_some());
    assert!(!eko::env::args().is_empty());
    assert!(!eko::env::environ().is_empty());
    let td = eko::env::temp_dir();
    assert!(!td.is_empty());

    let tmp = eko::file::TempDir::new("eko-smoke-", "").expect("TempDir::new");
    let sub = tmp.path().join("a/b");
    eko::fs::create_dir_all(&sub).expect("create_dir_all");
    let fpath = sub.join("hello.bin");
    eko::file::write(&fpath, b"hello-ekostd").expect("write");
    let data = eko::file::read(&fpath).expect("read");
    assert_eq!(data, b"hello-ekostd");

    let meta = eko::file::metadata(&fpath).expect("metadata");
    assert!(meta.is_file());
    assert_eq!(meta.len(), 12);

    let f = eko::file::File::open(&fpath).expect("open");
    let mapped = unsafe { eko::mmap::Mmap::map(f) }.expect("Mmap::map");
    assert_eq!(&*mapped, b"hello-ekostd");
    drop(mapped);

    let mut anon = eko::mmap::MmapMut::map_anon(4096).expect("map_anon");
    anon[..4].copy_from_slice(b"ABCD");
    let ro = anon.make_read_only().expect("make_read_only");
    assert_eq!(&ro[..4], b"ABCD");
    drop(ro);

    let names = eko::fs::read_dir_names(sub.to_str().unwrap()).expect("read_dir_names");
    assert_eq!(names, vec!["hello.bin"]);

    let fpath2 = sub.join("hello2.bin");
    eko::file::rename(&fpath, &fpath2).expect("rename");
    assert!(!eko::file::exists(&fpath));
    assert!(eko::file::exists(&fpath2));
}

#[test]
fn net_tcp_udp_and_poll() {
    use eko::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, TcpStream, UdpSocket};

    let lo = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0));
    let listener = TcpListener::bind(lo).expect("TcpListener::bind");
    let addr = listener.local_addr().expect("local_addr");

    let client_thread = eko::thread::spawn(move || {
        let stream = TcpStream::connect(addr).expect("TcpStream::connect");
        stream.write_all(b"ping").expect("write_all");
        let mut buf = [0u8; 4];
        let n = stream.read(&mut buf).expect("read");
        assert_eq!(&buf[..n], b"pong");
    })
    .expect("spawn");

    let (server_stream, _) = listener.accept().expect("accept");
    let mut fds = [eko::poll::PollFd {
        fd: server_stream.as_raw_fd(),
        events: eko::poll::POLLIN,
        revents: 0,
    }];
    let ready = eko::poll::poll(&mut fds, 2000).expect("poll");
    assert!(ready >= 1 && (fds[0].revents & eko::poll::POLLIN) != 0);
    let mut buf = [0u8; 4];
    let n = server_stream.read(&mut buf).expect("server read");
    assert_eq!(&buf[..n], b"ping");
    server_stream.write_all(b"pong").expect("server write_all");
    client_thread.join().expect("join");

    let u1 = UdpSocket::bind(lo).expect("udp bind 1");
    let u2 = UdpSocket::bind(lo).expect("udp bind 2");
    let u2_addr = u2.local_addr().expect("udp local_addr");
    u1.send_to(b"udp-ok", u2_addr).expect("send_to");
    let mut ubuf = [0u8; 16];
    let (un, _) = u2.recv_from(&mut ubuf).expect("recv_from");
    assert_eq!(&ubuf[..un], b"udp-ok");
}
