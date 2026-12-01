use jingzhe::HttpBackend;

pub fn backend() -> HttpBackend {
    if HttpBackend::Reqwest.is_enabled() {
        HttpBackend::Reqwest
    } else {
        HttpBackend::Ureq
    }
}
