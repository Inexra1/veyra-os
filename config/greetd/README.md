# greetd configuration

`config.toml.example` is a starting template for Debian systems using greetd's bundled text greeter, agreety.

After a successful login, agreety starts labwc directly. This keeps the initial login path small and avoids adding a separate greeter package.

## Important

- The example uses the Debian Trixie greetd service account name `_greetd`; verify it against the installed package on the target release.
- `vt = "next"` asks greetd to select an available virtual terminal. Confirm this does not conflict with the target machine's getty/display-manager setup.
- This template does not configure automatic login.
- Do not enable greetd or replace an existing display manager until Veyra has been tested from a recovery-capable environment.
- A text greeter is intentional for the first prototype. A graphical greeter can be evaluated later.

## Planned installation

The example is intended to be reviewed and then installed as `/etc/greetd/config.toml` by the image-building process. It is not copied into place by a script yet.

## Validation

CI checks TOML syntax and required fields. It cannot verify PAM authentication, account permissions, virtual-terminal switching, compositor startup or logout behavior. Those require a real Debian test system or virtual machine.
