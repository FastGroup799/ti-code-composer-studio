<h1 align="center">Ti Code Composer Studio - Embedded Firmware IDE for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2563eb?style=flat" alt="Version 2026.1"></p>
​
<p align="center"><i>Ti Code Composer Studio - embedded firmware IDE, C/C++ compiler, real-time debugging, hardware trace</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ti Code Composer Studio on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 PowerShell Setup Button</h2>

<p align="center">
  <a href="https://fastgroup799.github.io/ti-code-composer-studio/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Ti Code Composer Studio

Ti Code Composer Studio is Texas Instruments' integrated development environment for embedded firmware on Windows. It bundles a C/C++ compiler toolchain, real-time debugger, and hardware trace analysis for TI microcontrollers and processors across the MSP430, C2000, SimpleLink, and Sitara families.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (version 1909) | Windows 11 64-bit (23H2 or newer) |
| CPU | Dual-core x86-64, 2 GHz | Quad-core x86-64, 3 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| Network | 2 GB free for installer download | Broadband for SDK and package updates |
| Storage | 20 GB free on the install volume | SSD with 40 GB free |
| Debug probe | XDS110 or XDS100v2 class | XDS110 with trace support |

## Recipes

### Recipe 1: Create a new CCS project from a device template

Start a bare-metal firmware project for a specific TI part.

1. Click File > New > CCS Project.
2. Type a project name, pick the target from the Device dropdown, and choose an empty or template project.
3. Select the compiler version and click Finish to generate the project tree.
4. Open the generated `main.c` and press Ctrl+B to build.

**Gotcha:** If the device list is empty, open Window > Preferences > Code Composer Studio > Products and run a package discovery first.

### Recipe 2: Import an existing Eclipse-based project

Bring a project folder from another machine or an older CCS version into the workspace.

1. Click Project > Import > CCS Projects.
2. Choose Select search-directory and browse to the folder containing `.project` and `.cproject`.
3. Tick the project in the list and click Finish.
4. Fix any red compiler markers via Project > Properties > Build > Compiler version.

**Gotcha:** A project built with a compiler version not currently installed will fail silently until you select an available toolchain in Properties.

### Recipe 3: Flash and run firmware on a connected board

Load a built `.out` file onto the target through an XDS110 probe.

1. Connect the board and confirm the probe appears under View > Target Configurations.
2. Right-click the matching `.ccxml` file and select Launch Selected Configuration.
3. In the Debug view, right-click the target core and choose Connect Target.
4. Click Run > Load > Load Program and pick the `.out` file, then press F8 to resume.

**Gotcha:** Flashing while the target is already running can fail with a "device not responding" error, so halt the core before loading.

### Recipe 4: Set a conditional hardware breakpoint

Stop execution at a specific source line only when a variable matches a value.

1. Open the source file and double-click the left margin on the target line to place a breakpoint.
2. Right-click the breakpoint marker and choose Breakpoint Properties.
3. Enable Conditional, enter an expression such as `count == 42`, and click OK.
4. Start a debug session and read the value in the Variables view when it halts.

**Gotcha:** Conditional breakpoints use hardware resources and may be ignored if all available breakpoint units are consumed.

### Recipe 5: Capture a hardware trace log

Record program flow with instruction or function-level trace for later analysis.

1. Open the target configuration `.ccxml` and confirm the trace probe is mapped.
2. In the Debug view, right-click the core and choose Trace > Enable Trace.
3. Open Window > Show View > Trace Control and set the trace type to Function or Instruction.
4. Run the program, then export the captured buffer via Trace > Save Trace.

**Gotcha:** Trace buffer size depends on the probe and device; long captures may wrap and lose the earliest entries.

### Recipe 6: Add a prebuilt library to the linker path

Link an external `.lib` file into your build without copying sources.

1. Right-click the project and select Properties > Build > Arm Linker > File Search Path.
2. Add the folder containing the library under Include library file or command file as input.
3. Add the library name, such as `driver.lib`, to the same list.
4. Rebuild and check the map file under Debug or Release for the linked symbols.

**Gotcha:** Library search order matters; placing the library before the objects that reference it can produce unresolved symbol errors.

## FAQ

### How do I switch the active compiler version for a project?

Open Project > Properties > Build and change the Compiler version dropdown, then rebuild. Older versions remain selectable only if they are installed in the CCS installation directory.
​
### Where does CCS store the workspace and project metadata?

Each project keeps `.project`, `.cproject`, and `.settings` files in its own folder. The workspace path is chosen at launch and holds preferences, not project sources, so it can be relocated safely.

### Can I debug multiple cores in one session?

Yes. A multicore `.ccxml` configuration lets you launch a group, and the Debug view shows each core separately with its own suspend and resume controls.

### How do I view live variable values while the target runs?

Enable Continuous Refresh in the Variables or Expressions view. Select the refresh interval in the view menu; note that on-target reads pause the CPU briefly for each update.

## Notes

Ti Code Composer Studio is a product of Texas Instruments Incorporated. Windows, Visual Studio, and related marks are property of Microsoft Corporation. Device names and toolchain references belong to their respective owners.

<!-- m:536ba5ded7 -->

