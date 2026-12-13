# Veyra desktop diagnostics

Run `veyra-doctor` from a terminal to inspect the current Veyra session.

The read-only report checks the Wayland session identity and socket, required Veyra shell executables, and optional desktop tools. Results are grouped into PASS, WARN and FAIL. Missing required components produce a non-zero exit status, allowing support scripts to detect an incomplete session.

The command does not install packages, change settings, edit configuration, restart services or inspect personal files. Optional tools such as Mako, Foot, PCManFM, NetworkManager and PipeWire are reported as warnings when unavailable.

A passing report only confirms that inspected environment variables, socket paths and executables are present. It does not prove that the compositor, panel, dock, audio, networking or hardware works correctly.


## Machine-readable output

Use `veyra-doctor --json` to print the same checks as a JSON object. Each check contains a stable `name`, a `status` value (`pass`, `warn` or `fail`) and a human-readable `detail`. A summary object reports the number of checks in each state. This is intended for support scripts and future desktop reporting integrations.

Use `veyra-doctor --help` to display command usage. Unknown command-line options are rejected with exit status 2. As with the normal report, a failed required check returns exit status 1; warnings alone do not fail the command.

The JSON format is a diagnostic interface, not a guarantee that the underlying hardware or desktop feature is operational.
