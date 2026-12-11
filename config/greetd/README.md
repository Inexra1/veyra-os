# greetd configuration

Veyra provides two greetd templates:

- `config.toml.example`: password-based login using greetd's bundled text greeter, agreety.
- `config.toml.autologin.example`: optional automatic desktop login for a single-user personal computer.

## Automatic login

The automatic-login template uses greetd's `initial_session` to start the Veyra session wrapper as the standard user named `veyra`. The installer must replace that placeholder with the actual non-root account created during setup. It must never use `root`.

greetd starts the initial session once after boot. If that session ends, greetd falls back to the normal agreety login screen. This preserves a way to sign in after logging out rather than repeatedly restarting the desktop.

For a single-user personal installation, the planned Veyra installer should preselect automatic login so the computer opens directly to the desktop, while still allowing the user to choose password login instead. On shared computers or devices that may be left unattended, choose password login. Automatic login is convenient, but anyone with physical access may reach the desktop and the user's files. Automatic login does not remove a disk-encryption unlock prompt; full-disk encryption may still ask for its passphrase during startup.

## Normal login

After a successful agreety login, the greeter starts `/usr/bin/veyra-session`, which launches labwc with Veyra's session identity. This keeps the initial login path small and avoids adding a separate greeter package.

## Important

- The examples use the Debian Trixie greetd service account name `_greetd`; verify it against the installed package on the target release.
- `vt = "next"` asks greetd to select an available virtual terminal. Confirm this does not conflict with the target machine's getty/display-manager setup.
- Do not enable greetd or replace an existing display manager until Veyra has been tested from a recovery-capable environment.
- A text greeter is intentional for the first prototype. A graphical greeter can be evaluated later.

## Planned installation

The image-building process will select one template and install it as `/etc/greetd/config.toml`. For automatic login, it must substitute the real standard username before installation. No installer currently performs this step.

## Validation

CI checks TOML syntax and the expected settings in both templates. It cannot verify PAM authentication, account permissions, virtual-terminal switching, compositor startup or logout behavior. Those require a real Debian test system or virtual machine.
