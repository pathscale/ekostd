use crate::clone::Clone;
use crate::cmp::{Eq, Ord, Ordering, PartialEq, PartialOrd};
use crate::default::Default;
use crate::fmt;
use crate::hash::{Hash, Hasher};
use crate::marker::Copy;

pub struct Ipv4Addr {
    octets: [u8; 4],
}

impl Copy for Ipv4Addr {}
impl Clone for Ipv4Addr {
    fn clone(&self) -> Self {
        *self
    }
}
impl PartialEq for Ipv4Addr {
    fn eq(&self, other: &Self) -> bool {
        self.octets == other.octets
    }
}
impl Eq for Ipv4Addr {}
impl PartialOrd for Ipv4Addr {
    fn partial_cmp(&self, other: &Self) -> crate::option::Option<Ordering> {
        crate::option::Option::Some(self.cmp(other))
    }
}
impl Ord for Ipv4Addr {
    fn cmp(&self, other: &Self) -> Ordering {
        self.octets.cmp(&other.octets)
    }
}
impl Default for Ipv4Addr {
    fn default() -> Self {
        Self::UNSPECIFIED
    }
}
impl Hash for Ipv4Addr {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.octets.hash(state);
    }
}
impl fmt::Debug for Ipv4Addr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
impl fmt::Display for Ipv4Addr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}.{}.{}.{}",
            self.octets[0], self.octets[1], self.octets[2], self.octets[3]
        )
    }
}

impl Ipv4Addr {
    pub const UNSPECIFIED: Self = Self {
        octets: [0, 0, 0, 0],
    };
    pub const LOCALHOST: Self = Self {
        octets: [127, 0, 0, 1],
    };
    pub const BROADCAST: Self = Self {
        octets: [255, 255, 255, 255],
    };

    pub const fn new(a: u8, b: u8, c: u8, d: u8) -> Self {
        Self {
            octets: [a, b, c, d],
        }
    }

    pub const fn from_octets(octets: [u8; 4]) -> Self {
        Self { octets }
    }

    pub const fn octets(&self) -> [u8; 4] {
        self.octets
    }

    pub const fn to_bits(self) -> u32 {
        u32::from_be_bytes(self.octets)
    }

    pub const fn from_bits(bits: u32) -> Self {
        Self {
            octets: bits.to_be_bytes(),
        }
    }

    pub const fn is_unspecified(&self) -> bool {
        self.to_bits() == 0
    }

    pub const fn is_loopback(&self) -> bool {
        self.octets[0] == 127
    }

    pub const fn is_private(&self) -> bool {
        match self.octets {
            [10, ..] => true,
            [172, b, ..] if b >= 16 && b <= 31 => true,
            [192, 168, ..] => true,
            _ => false,
        }
    }

    pub const fn is_link_local(&self) -> bool {
        matches!(self.octets, [169, 254, ..])
    }

    pub const fn is_multicast(&self) -> bool {
        self.octets[0] >= 224 && self.octets[0] <= 239
    }

    pub const fn is_broadcast(&self) -> bool {
        self.to_bits() == u32::MAX
    }

    pub const fn is_documentation(&self) -> bool {
        matches!(
            self.octets,
            [192, 0, 2, _] | [198, 51, 100, _] | [203, 0, 113, _]
        )
    }

    pub const fn to_ipv6_compatible(&self) -> Ipv6Addr {
        let [a, b, c, d] = self.octets;
        Ipv6Addr::from_octets([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, a, b, c, d])
    }

    pub const fn to_ipv6_mapped(&self) -> Ipv6Addr {
        let [a, b, c, d] = self.octets;
        Ipv6Addr::from_octets([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, a, b, c, d])
    }
}

impl crate::convert::From<[u8; 4]> for Ipv4Addr {
    fn from(octets: [u8; 4]) -> Self {
        Self { octets }
    }
}

impl crate::convert::From<Ipv4Addr> for [u8; 4] {
    fn from(ip: Ipv4Addr) -> Self {
        ip.octets
    }
}

impl crate::convert::From<u32> for Ipv4Addr {
    fn from(bits: u32) -> Self {
        Self::from_bits(bits)
    }
}

impl crate::convert::From<Ipv4Addr> for u32 {
    fn from(ip: Ipv4Addr) -> Self {
        ip.to_bits()
    }
}

pub struct Ipv6Addr {
    octets: [u8; 16],
}

impl Copy for Ipv6Addr {}
impl Clone for Ipv6Addr {
    fn clone(&self) -> Self {
        *self
    }
}
impl PartialEq for Ipv6Addr {
    fn eq(&self, other: &Self) -> bool {
        self.octets == other.octets
    }
}
impl Eq for Ipv6Addr {}
impl PartialOrd for Ipv6Addr {
    fn partial_cmp(&self, other: &Self) -> crate::option::Option<Ordering> {
        crate::option::Option::Some(self.cmp(other))
    }
}
impl Ord for Ipv6Addr {
    fn cmp(&self, other: &Self) -> Ordering {
        self.octets.cmp(&other.octets)
    }
}
impl Default for Ipv6Addr {
    fn default() -> Self {
        Self::UNSPECIFIED
    }
}
impl Hash for Ipv6Addr {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.octets.hash(state);
    }
}
impl fmt::Debug for Ipv6Addr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
impl fmt::Display for Ipv6Addr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let segs = self.segments();
        write!(
            f,
            "{:x}:{:x}:{:x}:{:x}:{:x}:{:x}:{:x}:{:x}",
            segs[0], segs[1], segs[2], segs[3], segs[4], segs[5], segs[6], segs[7]
        )
    }
}

impl Ipv6Addr {
    pub const UNSPECIFIED: Self = Self { octets: [0; 16] };
    pub const LOCALHOST: Self = Self {
        octets: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    };

    pub const fn new(
        a: u16,
        b: u16,
        c: u16,
        d: u16,
        e: u16,
        g: u16,
        h: u16,
        i: u16,
    ) -> Self {
        let ab = a.to_be_bytes();
        let bb = b.to_be_bytes();
        let cb = c.to_be_bytes();
        let db = d.to_be_bytes();
        let eb = e.to_be_bytes();
        let gb = g.to_be_bytes();
        let hb = h.to_be_bytes();
        let ib = i.to_be_bytes();
        Self {
            octets: [
                ab[0], ab[1], bb[0], bb[1], cb[0], cb[1], db[0], db[1], eb[0], eb[1], gb[0],
                gb[1], hb[0], hb[1], ib[0], ib[1],
            ],
        }
    }

    pub const fn from_octets(octets: [u8; 16]) -> Self {
        Self { octets }
    }

    pub const fn octets(&self) -> [u8; 16] {
        self.octets
    }

    pub const fn segments(&self) -> [u16; 8] {
        [
            u16::from_be_bytes([self.octets[0], self.octets[1]]),
            u16::from_be_bytes([self.octets[2], self.octets[3]]),
            u16::from_be_bytes([self.octets[4], self.octets[5]]),
            u16::from_be_bytes([self.octets[6], self.octets[7]]),
            u16::from_be_bytes([self.octets[8], self.octets[9]]),
            u16::from_be_bytes([self.octets[10], self.octets[11]]),
            u16::from_be_bytes([self.octets[12], self.octets[13]]),
            u16::from_be_bytes([self.octets[14], self.octets[15]]),
        ]
    }

    pub const fn to_bits(self) -> u128 {
        u128::from_be_bytes(self.octets)
    }

    pub const fn from_bits(bits: u128) -> Self {
        Self {
            octets: bits.to_be_bytes(),
        }
    }

    pub const fn is_unspecified(&self) -> bool {
        self.to_bits() == 0
    }

    pub const fn is_loopback(&self) -> bool {
        self.to_bits() == 1
    }

    pub const fn is_multicast(&self) -> bool {
        self.octets[0] == 0xff
    }

    pub const fn is_unicast_link_local(&self) -> bool {
        (self.segments()[0] & 0xffc0) == 0xfe80
    }

    pub const fn is_unique_local(&self) -> bool {
        (self.segments()[0] & 0xfe00) == 0xfc00
    }

    pub const fn to_ipv4_mapped(&self) -> crate::option::Option<Ipv4Addr> {
        match self.octets {
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, a, b, c, d] => {
                crate::option::Option::Some(Ipv4Addr::new(a, b, c, d))
            }
            _ => crate::option::Option::None,
        }
    }

    pub const fn to_ipv4(&self) -> crate::option::Option<Ipv4Addr> {
        match self.octets {
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, a, b, c, d]
            | [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, a, b, c, d] => {
                crate::option::Option::Some(Ipv4Addr::new(a, b, c, d))
            }
            _ => crate::option::Option::None,
        }
    }
}

impl crate::convert::From<[u8; 16]> for Ipv6Addr {
    fn from(octets: [u8; 16]) -> Self {
        Self { octets }
    }
}

impl crate::convert::From<Ipv6Addr> for [u8; 16] {
    fn from(ip: Ipv6Addr) -> Self {
        ip.octets
    }
}

impl crate::convert::From<[u16; 8]> for Ipv6Addr {
    fn from(segs: [u16; 8]) -> Self {
        Self::new(
            segs[0], segs[1], segs[2], segs[3], segs[4], segs[5], segs[6], segs[7],
        )
    }
}

impl crate::convert::From<Ipv6Addr> for [u16; 8] {
    fn from(ip: Ipv6Addr) -> Self {
        ip.segments()
    }
}

impl crate::convert::From<u128> for Ipv6Addr {
    fn from(bits: u128) -> Self {
        Self::from_bits(bits)
    }
}

impl crate::convert::From<Ipv6Addr> for u128 {
    fn from(ip: Ipv6Addr) -> Self {
        ip.to_bits()
    }
}

pub enum IpAddr {
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}

impl Copy for IpAddr {}
impl Clone for IpAddr {
    fn clone(&self) -> Self {
        *self
    }
}
impl PartialEq for IpAddr {
    fn eq(&self, other: &Self) -> bool {
        match (*self, *other) {
            (IpAddr::V4(a), IpAddr::V4(b)) => a == b,
            (IpAddr::V6(a), IpAddr::V6(b)) => a == b,
            _ => false,
        }
    }
}
impl Eq for IpAddr {}
impl PartialOrd for IpAddr {
    fn partial_cmp(&self, other: &Self) -> crate::option::Option<Ordering> {
        crate::option::Option::Some(self.cmp(other))
    }
}
impl Ord for IpAddr {
    fn cmp(&self, other: &Self) -> Ordering {
        match (*self, *other) {
            (IpAddr::V4(a), IpAddr::V4(b)) => a.cmp(&b),
            (IpAddr::V6(a), IpAddr::V6(b)) => a.cmp(&b),
            (IpAddr::V4(_), IpAddr::V6(_)) => Ordering::Less,
            (IpAddr::V6(_), IpAddr::V4(_)) => Ordering::Greater,
        }
    }
}
impl IpAddr {
    pub const fn is_unspecified(&self) -> bool {
        match self {
            IpAddr::V4(a) => a.is_unspecified(),
            IpAddr::V6(a) => a.is_unspecified(),
        }
    }
    pub const fn is_loopback(&self) -> bool {
        match self {
            IpAddr::V4(a) => a.is_loopback(),
            IpAddr::V6(a) => a.is_loopback(),
        }
    }
    pub const fn is_multicast(&self) -> bool {
        match self {
            IpAddr::V4(a) => a.is_multicast(),
            IpAddr::V6(a) => a.is_multicast(),
        }
    }
    pub const fn is_ipv4(&self) -> bool {
        matches!(*self, IpAddr::V4(_))
    }
    pub const fn is_ipv6(&self) -> bool {
        matches!(*self, IpAddr::V6(_))
    }
}
impl crate::convert::From<Ipv4Addr> for IpAddr {
    fn from(ip: Ipv4Addr) -> Self {
        IpAddr::V4(ip)
    }
}
impl crate::convert::From<Ipv6Addr> for IpAddr {
    fn from(ip: Ipv6Addr) -> Self {
        IpAddr::V6(ip)
    }
}
impl crate::convert::From<[u8; 4]> for IpAddr {
    fn from(octets: [u8; 4]) -> Self {
        IpAddr::V4(Ipv4Addr::from(octets))
    }
}
impl crate::convert::From<[u8; 16]> for IpAddr {
    fn from(octets: [u8; 16]) -> Self {
        IpAddr::V6(Ipv6Addr::from(octets))
    }
}
impl crate::convert::From<[u16; 8]> for IpAddr {
    fn from(segs: [u16; 8]) -> Self {
        IpAddr::V6(Ipv6Addr::from(segs))
    }
}
impl Hash for IpAddr {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            IpAddr::V4(a) => {
                0u8.hash(state);
                a.hash(state);
            }
            IpAddr::V6(a) => {
                1u8.hash(state);
                a.hash(state);
            }
        }
    }
}
impl fmt::Debug for IpAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
impl fmt::Display for IpAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IpAddr::V4(a) => fmt::Display::fmt(a, f),
            IpAddr::V6(a) => fmt::Display::fmt(a, f),
        }
    }
}

pub struct SocketAddrV4 {
    ip: Ipv4Addr,
    port: u16,
}

impl Copy for SocketAddrV4 {}
impl Clone for SocketAddrV4 {
    fn clone(&self) -> Self {
        *self
    }
}
impl PartialEq for SocketAddrV4 {
    fn eq(&self, other: &Self) -> bool {
        self.ip == other.ip && self.port == other.port
    }
}
impl Eq for SocketAddrV4 {}
impl PartialOrd for SocketAddrV4 {
    fn partial_cmp(&self, other: &Self) -> crate::option::Option<Ordering> {
        crate::option::Option::Some(self.cmp(other))
    }
}
impl Ord for SocketAddrV4 {
    fn cmp(&self, other: &Self) -> Ordering {
        self.ip.cmp(&other.ip).then_with(|| self.port.cmp(&other.port))
    }
}
impl Hash for SocketAddrV4 {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.ip.hash(state);
        self.port.hash(state);
    }
}
impl fmt::Debug for SocketAddrV4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
impl fmt::Display for SocketAddrV4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.ip, self.port)
    }
}

impl SocketAddrV4 {
    pub const fn new(ip: Ipv4Addr, port: u16) -> Self {
        Self { ip, port }
    }
    pub const fn ip(&self) -> &Ipv4Addr {
        &self.ip
    }
    pub fn set_ip(&mut self, new_ip: Ipv4Addr) {
        self.ip = new_ip;
    }
    pub const fn port(&self) -> u16 {
        self.port
    }
    pub fn set_port(&mut self, new_port: u16) {
        self.port = new_port;
    }
}

pub struct SocketAddrV6 {
    ip: Ipv6Addr,
    port: u16,
    flowinfo: u32,
    scope_id: u32,
}

impl Copy for SocketAddrV6 {}
impl Clone for SocketAddrV6 {
    fn clone(&self) -> Self {
        *self
    }
}
impl PartialEq for SocketAddrV6 {
    fn eq(&self, other: &Self) -> bool {
        self.ip == other.ip
            && self.port == other.port
            && self.flowinfo == other.flowinfo
            && self.scope_id == other.scope_id
    }
}
impl Eq for SocketAddrV6 {}
impl PartialOrd for SocketAddrV6 {
    fn partial_cmp(&self, other: &Self) -> crate::option::Option<Ordering> {
        crate::option::Option::Some(self.cmp(other))
    }
}
impl Ord for SocketAddrV6 {
    fn cmp(&self, other: &Self) -> Ordering {
        self.ip
            .cmp(&other.ip)
            .then_with(|| self.port.cmp(&other.port))
            .then_with(|| self.flowinfo.cmp(&other.flowinfo))
            .then_with(|| self.scope_id.cmp(&other.scope_id))
    }
}
impl Hash for SocketAddrV6 {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.ip.hash(state);
        self.port.hash(state);
        self.flowinfo.hash(state);
        self.scope_id.hash(state);
    }
}
impl fmt::Debug for SocketAddrV6 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
impl fmt::Display for SocketAddrV6 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]:{}", self.ip, self.port)
    }
}

impl SocketAddrV6 {
    pub const fn new(ip: Ipv6Addr, port: u16, flowinfo: u32, scope_id: u32) -> Self {
        Self {
            ip,
            port,
            flowinfo,
            scope_id,
        }
    }
    pub const fn ip(&self) -> &Ipv6Addr {
        &self.ip
    }
    pub fn set_ip(&mut self, new_ip: Ipv6Addr) {
        self.ip = new_ip;
    }
    pub const fn port(&self) -> u16 {
        self.port
    }
    pub fn set_port(&mut self, new_port: u16) {
        self.port = new_port;
    }
    pub const fn flowinfo(&self) -> u32 {
        self.flowinfo
    }
    pub fn set_flowinfo(&mut self, new_flowinfo: u32) {
        self.flowinfo = new_flowinfo;
    }
    pub const fn scope_id(&self) -> u32 {
        self.scope_id
    }
    pub fn set_scope_id(&mut self, new_scope_id: u32) {
        self.scope_id = new_scope_id;
    }
}

pub enum SocketAddr {
    V4(SocketAddrV4),
    V6(SocketAddrV6),
}

impl Copy for SocketAddr {}
impl Clone for SocketAddr {
    fn clone(&self) -> Self {
        *self
    }
}
impl PartialEq for SocketAddr {
    fn eq(&self, other: &Self) -> bool {
        match (*self, *other) {
            (SocketAddr::V4(a), SocketAddr::V4(b)) => a == b,
            (SocketAddr::V6(a), SocketAddr::V6(b)) => a == b,
            _ => false,
        }
    }
}
impl Eq for SocketAddr {}
impl PartialOrd for SocketAddr {
    fn partial_cmp(&self, other: &Self) -> crate::option::Option<Ordering> {
        crate::option::Option::Some(self.cmp(other))
    }
}
impl Ord for SocketAddr {
    fn cmp(&self, other: &Self) -> Ordering {
        match (*self, *other) {
            (SocketAddr::V4(a), SocketAddr::V4(b)) => a.cmp(&b),
            (SocketAddr::V6(a), SocketAddr::V6(b)) => a.cmp(&b),
            (SocketAddr::V4(_), SocketAddr::V6(_)) => Ordering::Less,
            (SocketAddr::V6(_), SocketAddr::V4(_)) => Ordering::Greater,
        }
    }
}
impl Hash for SocketAddr {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            SocketAddr::V4(a) => {
                0u8.hash(state);
                a.hash(state);
            }
            SocketAddr::V6(a) => {
                1u8.hash(state);
                a.hash(state);
            }
        }
    }
}
impl fmt::Debug for SocketAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
impl fmt::Display for SocketAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SocketAddr::V4(a) => fmt::Display::fmt(a, f),
            SocketAddr::V6(a) => fmt::Display::fmt(a, f),
        }
    }
}

impl SocketAddr {
    pub const fn new(ip: IpAddr, port: u16) -> Self {
        match ip {
            IpAddr::V4(a) => SocketAddr::V4(SocketAddrV4::new(a, port)),
            IpAddr::V6(a) => SocketAddr::V6(SocketAddrV6::new(a, port, 0, 0)),
        }
    }

    pub const fn ip(&self) -> IpAddr {
        match *self {
            SocketAddr::V4(ref a) => IpAddr::V4(*a.ip()),
            SocketAddr::V6(ref a) => IpAddr::V6(*a.ip()),
        }
    }

    pub const fn port(&self) -> u16 {
        match *self {
            SocketAddr::V4(ref a) => a.port(),
            SocketAddr::V6(ref a) => a.port(),
        }
    }

    pub const fn is_ipv4(&self) -> bool {
        matches!(*self, SocketAddr::V4(_))
    }

    pub const fn is_ipv6(&self) -> bool {
        matches!(*self, SocketAddr::V6(_))
    }

    pub fn set_ip(&mut self, new_ip: IpAddr) {
        match (self, new_ip) {
            (SocketAddr::V4(a), IpAddr::V4(ip)) => a.set_ip(ip),
            (SocketAddr::V6(a), IpAddr::V6(ip)) => a.set_ip(ip),
            (slot, ip) => *slot = SocketAddr::new(ip, slot.port()),
        }
    }

    pub fn set_port(&mut self, new_port: u16) {
        match self {
            SocketAddr::V4(a) => a.set_port(new_port),
            SocketAddr::V6(a) => a.set_port(new_port),
        }
    }
}

impl crate::convert::From<SocketAddrV4> for SocketAddr {
    fn from(sock: SocketAddrV4) -> Self {
        SocketAddr::V4(sock)
    }
}

impl crate::convert::From<SocketAddrV6> for SocketAddr {
    fn from(sock: SocketAddrV6) -> Self {
        SocketAddr::V6(sock)
    }
}

impl<I: crate::convert::Into<IpAddr>> crate::convert::From<(I, u16)> for SocketAddr {
    fn from((ip, port): (I, u16)) -> Self {
        SocketAddr::new(ip.into(), port)
    }
}

pub struct AddrParseError(());

impl Copy for AddrParseError {}
impl Clone for AddrParseError {
    fn clone(&self) -> Self {
        *self
    }
}
impl PartialEq for AddrParseError {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}
impl Eq for AddrParseError {}
impl fmt::Debug for AddrParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AddrParseError")
    }
}
impl fmt::Display for AddrParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid IP address syntax")
    }
}
impl crate::error::Error for AddrParseError {}

fn parse_ipv4_bytes(bytes: &[u8]) -> crate::result::Result<Ipv4Addr, AddrParseError> {
    let mut octets = [0u8; 4];
    let mut part = 0usize;
    let mut i = 0usize;
    while part < 4 {
        if i >= bytes.len() {
            return crate::result::Result::Err(AddrParseError(()));
        }
        let start = i;
        let mut val: u16 = 0;
        while i < bytes.len() && bytes[i] != b'.' {
            let b = bytes[i];
            if !b.is_ascii_digit() {
                return crate::result::Result::Err(AddrParseError(()));
            }
            if i > start && bytes[start] == b'0' {
                return crate::result::Result::Err(AddrParseError(()));
            }
            val = val * 10 + (b - b'0') as u16;
            if val > 255 {
                return crate::result::Result::Err(AddrParseError(()));
            }
            i += 1;
        }
        if i == start {
            return crate::result::Result::Err(AddrParseError(()));
        }
        octets[part] = val as u8;
        part += 1;
        if part < 4 {
            if i >= bytes.len() || bytes[i] != b'.' {
                return crate::result::Result::Err(AddrParseError(()));
            }
            i += 1;
        }
    }
    if i != bytes.len() {
        return crate::result::Result::Err(AddrParseError(()));
    }
    crate::result::Result::Ok(Ipv4Addr { octets })
}

fn parse_ipv6_bytes(bytes: &[u8]) -> crate::result::Result<Ipv6Addr, AddrParseError> {
    if bytes.len() < 2 {
        return crate::result::Result::Err(AddrParseError(()));
    }
    let mut head = [0u16; 8];
    let mut head_len = 0usize;
    let mut tail = [0u16; 8];
    let mut tail_len = 0usize;
    let mut seen_ellipsis = false;
    let mut i = 0usize;

    if bytes[0] == b':' {
        if bytes[1] != b':' {
            return crate::result::Result::Err(AddrParseError(()));
        }
        seen_ellipsis = true;
        i = 2;
        if i == bytes.len() {
            return crate::result::Result::Ok(Ipv6Addr::UNSPECIFIED);
        }
    }

    while i < bytes.len() {
        let group_start = i;
        let mut has_dot = false;
        let mut scan = i;
        while scan < bytes.len() && bytes[scan] != b':' {
            if bytes[scan] == b'.' {
                has_dot = true;
            }
            scan += 1;
        }
        if has_dot {
            let v4 = parse_ipv4_bytes(&bytes[group_start..])?;
            let o = v4.octets();
            let hi = ((o[0] as u16) << 8) | (o[1] as u16);
            let lo = ((o[2] as u16) << 8) | (o[3] as u16);
            if seen_ellipsis {
                if head_len + tail_len + 2 > 7 {
                    return crate::result::Result::Err(AddrParseError(()));
                }
                tail[tail_len] = hi;
                tail[tail_len + 1] = lo;
                tail_len += 2;
            } else {
                if head_len + 2 != 8 {
                    return crate::result::Result::Err(AddrParseError(()));
                }
                head[head_len] = hi;
                head[head_len + 1] = lo;
                head_len += 2;
            }
            i = bytes.len();
            break;
        }

        let group_len = scan - group_start;
        if group_len == 0 || group_len > 4 {
            return crate::result::Result::Err(AddrParseError(()));
        }
        let mut val: u16 = 0;
        let mut j = group_start;
        while j < scan {
            let b = bytes[j];
            let digit = match b {
                b'0'..=b'9' => (b - b'0') as u16,
                b'a'..=b'f' => (b - b'a' + 10) as u16,
                b'A'..=b'F' => (b - b'A' + 10) as u16,
                _ => return crate::result::Result::Err(AddrParseError(())),
            };
            val = (val << 4) | digit;
            j += 1;
        }
        if seen_ellipsis {
            if head_len + tail_len >= 7 {
                return crate::result::Result::Err(AddrParseError(()));
            }
            tail[tail_len] = val;
            tail_len += 1;
        } else {
            if head_len >= 8 {
                return crate::result::Result::Err(AddrParseError(()));
            }
            head[head_len] = val;
            head_len += 1;
        }

        i = scan;
        if i == bytes.len() {
            break;
        }
        // bytes[i] == b':'
        i += 1;
        if i == bytes.len() {
            return crate::result::Result::Err(AddrParseError(()));
        }
        if bytes[i] == b':' {
            if seen_ellipsis {
                return crate::result::Result::Err(AddrParseError(()));
            }
            seen_ellipsis = true;
            i += 1;
            if i == bytes.len() {
                break;
            }
        }
    }

    let mut segs = [0u16; 8];
    if seen_ellipsis {
        if head_len + tail_len >= 8 {
            return crate::result::Result::Err(AddrParseError(()));
        }
        let mut k = 0usize;
        while k < head_len {
            segs[k] = head[k];
            k += 1;
        }
        let tail_start = 8 - tail_len;
        let mut t = 0usize;
        while t < tail_len {
            segs[tail_start + t] = tail[t];
            t += 1;
        }
    } else {
        if head_len != 8 {
            return crate::result::Result::Err(AddrParseError(()));
        }
        segs = head;
    }

    let mut octets = [0u8; 16];
    let mut s = 0usize;
    while s < 8 {
        octets[2 * s] = (segs[s] >> 8) as u8;
        octets[2 * s + 1] = (segs[s] & 0xff) as u8;
        s += 1;
    }
    crate::result::Result::Ok(Ipv6Addr { octets })
}

impl crate::str::FromStr for Ipv4Addr {
    type Err = AddrParseError;

    fn from_str(s: &str) -> crate::result::Result<Self, Self::Err> {
        parse_ipv4_bytes(s.as_bytes())
    }
}

impl crate::str::FromStr for Ipv6Addr {
    type Err = AddrParseError;

    fn from_str(s: &str) -> crate::result::Result<Self, Self::Err> {
        parse_ipv6_bytes(s.as_bytes())
    }
}

impl crate::str::FromStr for IpAddr {
    type Err = AddrParseError;

    fn from_str(s: &str) -> crate::result::Result<Self, Self::Err> {
        if let crate::result::Result::Ok(v4) = parse_ipv4_bytes(s.as_bytes()) {
            crate::result::Result::Ok(IpAddr::V4(v4))
        } else if let crate::result::Result::Ok(v6) = parse_ipv6_bytes(s.as_bytes()) {
            crate::result::Result::Ok(IpAddr::V6(v6))
        } else {
            crate::result::Result::Err(AddrParseError(()))
        }
    }
}

/// A decimal port with no sign, no leading `+`, and a value that fits in `u16`.
fn parse_port_bytes(bytes: &[u8]) -> crate::result::Result<u16, AddrParseError> {
    if bytes.is_empty() || bytes.len() > 5 {
        return crate::result::Result::Err(AddrParseError(()));
    }
    let mut value: u32 = 0;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b < b'0' || b > b'9' {
            return crate::result::Result::Err(AddrParseError(()));
        }
        value = value * 10 + (b - b'0') as u32;
        i += 1;
    }
    if value > u16::MAX as u32 {
        return crate::result::Result::Err(AddrParseError(()));
    }
    crate::result::Result::Ok(value as u16)
}

/// `a.b.c.d:port`
fn parse_socket_v4_bytes(bytes: &[u8]) -> crate::result::Result<SocketAddrV4, AddrParseError> {
    let mut colon = bytes.len();
    while colon > 0 {
        colon -= 1;
        if bytes[colon] == b':' {
            let ip = parse_ipv4_bytes(&bytes[..colon])?;
            let port = parse_port_bytes(&bytes[colon + 1..])?;
            return crate::result::Result::Ok(SocketAddrV4::new(ip, port));
        }
    }
    crate::result::Result::Err(AddrParseError(()))
}

/// `[v6]:port` or `[v6%scope]:port` with a decimal scope id.
fn parse_socket_v6_bytes(bytes: &[u8]) -> crate::result::Result<SocketAddrV6, AddrParseError> {
    if bytes.first() != crate::option::Option::Some(&b'[') {
        return crate::result::Result::Err(AddrParseError(()));
    }
    let mut close = 1usize;
    while close < bytes.len() && bytes[close] != b']' {
        close += 1;
    }
    if close >= bytes.len() || bytes.get(close + 1) != crate::option::Option::Some(&b':') {
        return crate::result::Result::Err(AddrParseError(()));
    }
    let inner = &bytes[1..close];
    let mut percent = inner.len();
    let mut i = 0usize;
    while i < inner.len() {
        if inner[i] == b'%' {
            percent = i;
            break;
        }
        i += 1;
    }
    let ip = parse_ipv6_bytes(&inner[..percent])?;
    let mut scope_id: u32 = 0;
    if percent < inner.len() {
        let scope = &inner[percent + 1..];
        if scope.is_empty() || scope.len() > 10 {
            return crate::result::Result::Err(AddrParseError(()));
        }
        let mut value: u64 = 0;
        let mut j = 0usize;
        while j < scope.len() {
            let b = scope[j];
            if b < b'0' || b > b'9' {
                return crate::result::Result::Err(AddrParseError(()));
            }
            value = value * 10 + (b - b'0') as u64;
            j += 1;
        }
        if value > u32::MAX as u64 {
            return crate::result::Result::Err(AddrParseError(()));
        }
        scope_id = value as u32;
    }
    let port = parse_port_bytes(&bytes[close + 2..])?;
    crate::result::Result::Ok(SocketAddrV6::new(ip, port, 0, scope_id))
}

impl crate::str::FromStr for SocketAddrV4 {
    type Err = AddrParseError;

    fn from_str(s: &str) -> crate::result::Result<Self, Self::Err> {
        parse_socket_v4_bytes(s.as_bytes())
    }
}

impl crate::str::FromStr for SocketAddrV6 {
    type Err = AddrParseError;

    fn from_str(s: &str) -> crate::result::Result<Self, Self::Err> {
        parse_socket_v6_bytes(s.as_bytes())
    }
}

impl crate::str::FromStr for SocketAddr {
    type Err = AddrParseError;

    fn from_str(s: &str) -> crate::result::Result<Self, Self::Err> {
        if let crate::result::Result::Ok(v4) = parse_socket_v4_bytes(s.as_bytes()) {
            crate::result::Result::Ok(SocketAddr::V4(v4))
        } else if let crate::result::Result::Ok(v6) = parse_socket_v6_bytes(s.as_bytes()) {
            crate::result::Result::Ok(SocketAddr::V6(v6))
        } else {
            crate::result::Result::Err(AddrParseError(()))
        }
    }
}
