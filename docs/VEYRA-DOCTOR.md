# Veyra desktop diagnostics

Run `veyra-doctor` from a terminal to inspect the current Veyra session.

The read-only report checks the Wayland session identity and socket, required Veyra shell executables, and optional desktop tools. Results are grouped into PASS, WARN and FAIL. Missing required components produce a non-zero exit status, allowing support scripts to detect an incomplete session.

The command does not install packages, change settings, edit configuration, restart services or inspect personal files. Optional tools such as Mako, Foot, PCManFM, NetworkManager and PipeWire are reported as warnings when unavailable.

A passing report only confirms that inspected environment variables, socket paths and executables are present. It does not prove that the compositor, panel, dock, audio, networking or hardware works correctly.
