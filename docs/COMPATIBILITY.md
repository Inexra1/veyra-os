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

Veyra targets older computers, including systems with 4 GB RAM.

- Keep Wine and Bottles optional so they do not increase the default installation footprint.
- Avoid running multiple compatibility environments in the background.
- Warn that browsers, IDEs, and Windows compatibility layers can use substantial memory.
- Measure idle and real-world memory use on the project's minimum supported hardware before publishing performance claims.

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
- Track child processes and wait until the application and its helper processes have exited before cleaning up.
- Stop Wine's per-prefix wineserver only after confirming that no other application is using that prefix. Never terminate shared Wine processes while another Windows application is still running.
- If no Windows applications remain, shut down the now-unused Wine environment and release its resources.
- During system shutdown, allow applications to close gracefully; the normal Linux shutdown process will stop remaining user processes. Do not promise that unsaved Windows-app work can be preserved after forced power-off.

This behavior is called **On-Demand Windows Compatibility**. Its goal is zero Wine/Bottles background activity when no Windows applications are open, not zero disk usage: installed compatibility components and prefixes still occupy storage.

### Acceptance tests for on-demand behavior

1. Boot and log in without opening a Windows application; verify no Wine process or wineserver is running.
2. Launch a supported test application; verify only its required compatibility environment starts.
3. Close it; verify helper processes exit and the unused wineserver is stopped safely.
4. Run two Windows applications sharing a prefix; closing one must not stop the other.
5. Reboot and verify compatibility components do not auto-start.
