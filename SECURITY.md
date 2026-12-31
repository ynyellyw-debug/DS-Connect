# Security Policy

## Reporting a Vulnerability

If you discover a security vulnerability in **DS Connect**, please **do not open a public GitHub issue**.

Instead, report it privately through GitHub Security Advisories:
https://github.com/ynyellyw-debug/DS-Connect/security/advisories/new

Please include:
- A clear description of the vulnerability and affected component (Rust backend, Win32/HID handling, UAC elevation flow, Tauri IPC, or frontend UI).
- Steps to reproduce or a proof-of-concept.
- Potential impact and Windows version details.

## Scope & External Dependencies

- **In Scope:** `src-tauri/` Rust backend, Tauri IPC commands, Win32 process/UAC/registry helpers, profile storage, and bundled frontend code (`src/`).
- **Out of Scope (Upstream):** Third-party kernel drivers or companion utilities such as Nefarius `ViGEmBus` and `HidHide` should be reported to their respective upstream maintainers.
