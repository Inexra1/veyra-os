# Veyra OS language policy

## Purpose

Veyra is a multi-language operating-system project. The goal is not to maximize the number of languages, but to choose an implementation language that delivers low memory use, predictable performance, safety, maintainability and reliable integration with Debian and Linux.

A compiled language is not automatically memory-efficient. Actual memory use depends on the libraries, runtime, allocation patterns, background services and architecture. Decisions should be supported by measurements on target hardware whenever practical.

## Approved languages

| Language | Status | Preferred use |
|---|---|---|
| Rust | Default | Desktop applications, core logic, system utilities and new standalone services |
| C | Approved | Linux interfaces, kernel-facing APIs, GLib/GIO integration and small native bridges |
| C++ | Approved | Native desktop or system components when mature C++ libraries, existing code or measured performance justify it |
| Assembly | Restricted | Small architecture-specific routines only when required; never as a general application language |

C and C++ are first-class options, not a requirement to rewrite existing Rust code. Prefer the simplest language that fits the component and can be maintained safely.

## Additional languages

Other languages can be proposed when a concrete component benefits from them. Evaluation should consider:

1. Runtime and baseline memory overhead.
2. Binary size and startup time.
3. Performance under realistic workloads.
4. Safety and security characteristics.
5. Availability and maintenance of Debian packages and toolchains.
6. Quality of Linux/Wayland/GTK integration.
7. Cross-language ABI, build and debugging complexity.
8. Long-term maintenance by the project.

Examples that may be evaluated:
- **Zig:** possible low-level utilities or native components where its toolchain and ecosystem are suitable.
- **C#:** optional applications only where the .NET runtime cost and deployment model are justified.
- **Python:** build scripts, developer tools and non-resident automation; avoid adding a Python runtime to core desktop services without a strong reason.
- **Shell:** small orchestration and packaging scripts, not complex system daemons.

These are candidates, not commitments or current implementation claims. Go, Java and other runtime-heavy choices are not automatically excluded, but must demonstrate that their runtime and memory footprint fit the component's requirements.

## Component boundaries

- Keep inter-language interfaces narrow and documented.
- Prefer stable C ABIs for Rust/C/C++ interoperability where practical.
- Avoid duplicating the same subsystem in multiple languages.
- Do not add a long-running daemon merely to wrap a library that can be called directly.
- Keep dependencies packaged through Debian where possible.
- Require tests and CI coverage for every language added to a component.
- Measure resident memory, startup time and responsiveness before claiming a language choice is more efficient.

## Decision rule

Rust is the default for new Veyra-specific code. C and C++ may be selected directly when they are a better engineering fit. Any additional language requires a short written rationale identifying the component, expected benefit, runtime/dependency cost and maintenance plan.

The below-1-GiB idle-memory objective remains a system-level design target, not a guarantee provided by any particular language.
