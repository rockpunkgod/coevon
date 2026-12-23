//! A small shop with orders, payments and refunds, for looking around before opening a project of one's own.

use std::path::{Path, PathBuf};

const FILES: [(&str, &str); 5] = [
    (
        "src/orders.py",
        "def create(data):\n    return data\n\n\ndef total(items):\n    return sum(items)\n",
    ),
    (
        "src/payments.py",
        "def pay(order):\n    return order\n\n\ndef settle():\n    return True\n",
    ),
    (
        "src/refunds.py",
        "def request(order):\n    return order\n\n\ndef status(refund):\n    return refund\n",
    ),
    ("src/notify.py", "def send(user, text):\n    return text\n"),
    (
        "web/refund_page.py",
        "def render(status):\n    return f'<p>{status}</p>'\n",
    ),
];

/// Writes the sample afresh in the window's own folder and returns its map.
pub fn write() -> std::io::Result<PathBuf> {
    let root = crate::model::state::base().join("sample/shop");
    if root.is_dir() {
        std::fs::remove_dir_all(&root)?;
    }
    let map = if crate::tr::current() == "zh-CN" {
        include_str!("../sample/zh.json")
    } else {
        include_str!("../sample/en.json")
    };
    for (path, text) in FILES.into_iter().chain([("docs/arch-map.json", map)]) {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().unwrap_or(Path::new("")))?;
        std::fs::write(file, text)?;
    }
    Ok(root.join("docs/arch-map.json"))
}
