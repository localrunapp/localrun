# Web Terminal

The Web Terminal provides a secure, browser-based SSH connection to your host machine. This is useful for quick maintenance tasks or checking system status without leaving the LocalRun dashboard.

## Features
- **Secure Access**: Authenticated via your LocalRun session.
- **Full Shell**: Access to your host's default shell (bash, zsh, etc.).
- **Copy/Paste**: Support for clipboard operations.

## Usage
1. Click on the **Terminal** icon in the sidebar.
2. The terminal will connect automatically.
3. Type commands as you would in a standard SSH session.

> [!WARNING]
> Be careful when running commands with `sudo`. The terminal runs with the privileges of the user running the LocalRun service.
