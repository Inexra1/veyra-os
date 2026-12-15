# Application Compatibility

Veyra OS is an x86_64 Debian-based Linux distribution. Application compatibility is a first-class project goal, especially for school, programming, and everyday browsing.

## Native Linux applications first

Prefer native Linux packages over running Windows builds when a supported Linux version exists. This is usually faster, integrates better with the desktop, and uses fewer resources.

### Java

- Provide OpenJDK through Debian's package repositories.
- Support both the Java runtime (JRE) and development kit (JDK).
- Keep Java versions explicit and document how to select the version required by a project.
- Do not bundle a Java runtime into the base image unless a specific application requires it.

### BlueJ

- Support the Linux build of BlueJ where available.
- Document its Java runtime/development-kit dependency.
- Add a guided installer or software-centre entry only after the package source, version, signature/checksum, and installation steps have been verified.
- Test launching BlueJ, compiling a small project, and saving/opening project files.

### Google Chrome

- Support the official Linux x86_64 package where its distribution and system requirements permit.
- Because Chrome is proprietary and may not be available in Debian's default repositories, obtain it only from Google's official distribution channel and verify package signatures.
- Keep Chromium as an optional open-source browser alternative.
- Do not make either browser mandatory in the minimal base installation.

## Windows-only applications

Some users may need Windows programs that do not have Linux versions.

- Offer Wine as an optional compatibility layer, not a required base component.
- Consider Bottles as an optional graphical manager for Wine environments.
- Explain that compatibility varies by application and version; some programs will not work correctly.
- Never promise that every Windows .exe or installer will run.
- Prefer native Linux versions when available.

## Resource-conscious design

Veyra is intended to support older computers, but this document does not impose a fixed minimum RAM capacity, disk capacity, CPU model, core count, or CPU clock speed. The reference to 4 GB RAM is an example of a modest system, not a minimum requirement or a compatibility guarantee.

Actual compatibility depends on the installed applications, workload, graphics support, and available resources. Systems with fewer resources may run more slowly or may not be suitable for heavier applications. Do not reject a computer solely because it falls below an undocumented RAM, storage, processor, or clock-speed threshold.

- Keep Wine and Bottles optional so they do not increase the default installation footprint.
- Avoid running multiple compatibility environments in the background.
- Warn that browsers, IDEs, and Windows compatibility layers can use substantial memory.
- Measure idle and real-world memory use on representative hardware before publishing performance claims.

## Acceptance tests

Before calling application support complete, test on a clean Veyra installation:

1. Install an OpenJDK runtime and development kit from configured repositories.
2. Run a Java program and compile a small example.
3. Install and launch BlueJ; create, compile, save, close, and reopen a sample project.
4. Install and launch Google Chrome from its verified official Linux package, if supported on the selected Debian release.
5. Confirm that Wine is optional and that its absence does not affect the base desktop.
6. Document tested versions, known limitations, and memory usage.

## Design principle

**Native Linux support first; Windows compatibility second.** This gives users the best performance and reliability while preserving an optional path for Windows-only software.


## On-demand Windows compatibility

Windows compatibility must not run as a permanent background service.

- Keep Wine and Bottles optional components; do not start them during normal boot or desktop login.
- When a user opens a Windows executable, the Veyra compatibility manager checks the file and asks for confirmation when appropriate, then starts only the required Wine environment.
- Use a separate, managed Wine prefix per application or application group when practical, so dependencies and settings do not conflict.
- Bottles is an optional graphical configuration tool. It does not need to remain open for an application launched by the compatibility manager.
- Keep Wine available for the entire desktop session once it has been started; closing one Windows application must not automatically stop Wine or its wineserver.
- Allow the user to launch additional Windows applications during the same session without repeatedly restarting the compatibility environment.
- Bottles is an optional graphical manager. It should not launch at boot or login; the user can open it when they want to manage Wine environments.
- Do not install an always-running Wine or Bottles service. Start compatibility processes only when the user launches a Windows application or explicitly opens Bottles.
- On normal shutdown or restart, let the session's Wine applications close gracefully and ensure remaining Wine processes are stopped as part of system shutdown. Do not promise that unsaved work can be preserved after forced power-off.
- After the next boot, Wine and Bottles must again be inactive until the user requests them.

This behavior is called **Session-Lifetime Windows Compatibility**: Wine may remain active after individual applications close, but it must not start automatically at boot and must not remain running after the system has shut down.

### Acceptance tests for session-lifetime behavior

1. Boot and log in without opening Bottles or a Windows application; verify no Wine process or wineserver is running.
2. Launch a supported Windows application; verify its Wine environment starts.
3. Close that application; verify Wine is not automatically terminated during the session.
4. Launch another Windows application in the same session; verify it can use the already-running compatibility environment where appropriate.
5. Open and close Bottles manually; verify it does not auto-start at login.
6. Shut down or restart; verify all Wine processes are stopped.
7. Boot again; verify Wine and Bottles remain inactive until requested.
