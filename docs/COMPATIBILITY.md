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
