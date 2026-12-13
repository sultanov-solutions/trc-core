//! Общее ядро Tray Remote Control: настройки, опрос машины, тексты, файлы, кластеры и перенос настроек
//! на телефон. Чистый код без процессов и сети: ssh, kubectl и russh запускают приложения.

#[macro_use]
pub mod lang;
pub mod config;
pub mod files;
pub mod kube;
pub mod pair;
pub mod poll;
pub mod ssh_text;

#[cfg(test)]
mod tests;
