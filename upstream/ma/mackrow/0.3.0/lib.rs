use mackrow::{lazy, qcomma, scirc, string, tern};

lazy!(pub PORT: usize = 443;);
lazy!(pub LABELS: Vec<String> { vec![string!("status {}", 200)] });

pub fn label(use_port: bool) -> String {
    let port = tern!(use_port ? (*PORT()) : 80);
    let mut suffix = String::new();
    scirc!(use_port ? suffix.push_str(qcomma!("ready", "secure")));
    string!("{} {}", port, suffix)
}
