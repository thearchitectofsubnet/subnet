# PiKVM V4 Plus

## Classification

- Category: Computing Infrastructure
- Subcategory: Remote Management
- Equipment Type: Hardware KVM-over-IP
- Manufacturer: PiKVM
- Model: V4 Plus
- Product Page: https://pikvm.org/products/
- Documentation: https://docs.pikvm.org/

## Purpose

The PiKVM V4 Plus provides hardware-level remote access and
management of physical computers.

It functions independently of the host operating system,
allowing remote interaction with a machine even when:

- The operating system is not installed.
- The operating system has crashed.
- The machine is stuck during boot.
- BIOS/UEFI configuration is required.
- The machine needs to be reinstalled.
- The machine is inaccessible through conventional remote
  administration software.

Its purpose is to provide a persistent remote management
interface for physical computing infrastructure.

## Why This Equipment Is Particularly Important

The PiKVM V4 Plus is not simply another remote desktop solution.

Conventional remote administration generally depends on
a functioning operating system, network stack and remote
access service on the target machine.

PiKVM operates at the hardware interface level.

This distinction makes it possible to access and recover
physical machines independently of their software state.

For an infrastructure built around experimentation,
modular computing, operating-system development, networking,
virtualization and hardware testing, this is particularly
valuable.

It provides a way to maintain control over physical machines
without requiring continuous physical access.

### Primary Reasons for Including It

1. Hardware-level independence

   Access the computer regardless of its operating-system
   state, including BIOS/UEFI and boot failures.

2. Remote recovery

   Recover machines that would otherwise require physical
   intervention.

3. Remote operating-system installation

   Mount installation media remotely and perform operating
   system installations or reinstalls.

4. Hardware experimentation

   Maintain remote access to physical machines used for
   testing different configurations, operating systems
   and hardware combinations.

5. Infrastructure administration

   Provide remote keyboard, video, mouse and serial-console
   access to supported equipment.

6. Expandability

   Support multi-machine management through the compatible
   PiKVM Switch ecosystem.

7. Independent connectivity options

   Support additional connectivity configurations,
   including compatible LTE/5G modem expansion.

## Core Capabilities

### 01. KVM-over-IP

- Remote HDMI video capture.
- Remote keyboard emulation.
- Remote mouse emulation.
- Browser-based remote control.
- Operating-system-independent access.
- BIOS/UEFI interaction.
- Remote boot configuration.
- Remote graphical installation and recovery.

### 02. Video and Audio

- HDMI video input.
- Video capture up to 1920 x 1200 at 60 FPS.
- H.264 and MJPEG streaming.
- HDMI audio support.
- Microphone support.
- Webcam forwarding.
- HDMI passthrough for a locally connected monitor.
- EDID configuration.

### 03. Virtual Media

- Virtual USB storage.
- Virtual CD/DVD emulation.
- Remote ISO mounting.
- Remote boot media.
- Operating-system installation.
- Recovery and diagnostic environments.
- USB mass-storage emulation.

### 04. Power Management

- ATX power control.
- Remote power-on.
- Remote shutdown.
- Remote reboot.
- Hardware reset through compatible motherboard
  connections.
- Hardware watchdog functionality.

### 05. Serial Console Management

- Dedicated RJ45 serial console.
- USB serial console.
- Remote serial access.
- Serial communication with compatible networking
  equipment and other hardware.

### 06. Networking

- Gigabit Ethernet.
- Wi-Fi connectivity.
- External antenna support.
- USB networking functionality.
- VPN-based remote access.
- SSH administration.
- LTE/5G modem expansion through compatible hardware.
- SIM card support for compatible modem configurations.

### 07. Hardware Features

- Internal USB 3.0 storage connectivity.
- USB-C host connectivity.
- RTC.
- OLED display.
- Locator LED.
- Beacon LED.
- Smart fan control.
- Fan monitoring.
- Kensington security slot.
- USB relay support.

## Multi-Machine Expansion

### PiKVM Switch

The V4 Plus supports the compatible PiKVM Switch ecosystem.

The switching architecture allows one PiKVM management
system to control multiple physical computers.

Documented expansion capabilities:

- Four host connections per switch.
- Up to five chained switches.
- Up to twenty host connections.
- Individual host switching.
- ATX control per supported host.
- Individual EDID configuration.
- HDMI dummy plug functionality.
- RGB port identification.

Important distinction:

The switching system provides access to multiple hosts,
but does not provide twenty simultaneous independent
KVM sessions.

This expansion is relevant if the physical computing
environment eventually develops into a multi-machine
laboratory or server infrastructure.

## Intended Applications

### Computing Laboratory

- Physical machine experimentation.
- BIOS/UEFI configuration.
- Operating-system testing.
- Bootloader experimentation.
- Hardware diagnostics.
- Remote recovery.

### Operating-System Development

- Testing custom operating-system installations.
- Managing physical test machines.
- Recovering failed installations.
- Testing boot configurations.
- Accessing machines during early boot.

### Networking Infrastructure

- Remote access to supported serial consoles.
- Router and switch administration.
- Firewall machine recovery.
- Network infrastructure maintenance.

### Server Infrastructure

- Out-of-band remote access.
- Remote operating-system installation.
- Hardware-level recovery.
- Physical server administration.

### Automation and Provisioning

- Remote installation workflows.
- Virtual media deployment.
- Hardware recovery workflows.
- Integration with external orchestration systems.

## Architectural Role

PiKVM belongs to the physical access and hardware
management layer of the computing infrastructure.

It should remain conceptually separate from:

- Operating-system configuration.
- Software deployment.
- System orchestration.
- Infrastructure monitoring.
- Network management.
- Virtualization management.
- Application management.

These systems may interact with PiKVM, but they serve
different responsibilities.

PiKVM provides the underlying remote physical access
mechanism.

## Dependencies and Complementary Equipment

Potential supporting equipment:

- Compatible host HDMI connection.
- USB host connection.
- ATX motherboard connection where power control
  is required.
- Dedicated network connectivity.
- Independent power supply for PiKVM.
- Compatible internal storage.
- Compatible LTE/5G modem where required.
- PiKVM Switch for multi-host expansion.
- Appropriate serial cables and adapters.

Exact cabling and compatibility must be established
for each target machine.

## Limitations and Considerations

- It is not a complete IPMI/BMC replacement.
- It does not automatically expose every motherboard
  sensor or hardware telemetry interface.
- It requires independent power.
- HDMI and USB connections must be available on the host.
- ATX control requires compatible physical connections.
- Cellular connectivity requires compatible additional
  hardware.
- Secure remote access should use an appropriately
  protected network architecture.

## Acquisition and Implementation Status

- Acquisition: Undecided
- Deployment: Undecided
- Integration: Undecided
- Multi-machine expansion: Undecided
- Connectivity architecture: Undecided
- Target machines: Undecided

This equipment is included in the infrastructure
catalogue independently of its acquisition stage.

Its final deployment position will be determined
when the computing infrastructure architecture
and physical machine inventory are established.

## Selection Rationale

The PiKVM V4 Plus is included because it addresses a
fundamental infrastructure requirement:

Maintaining remote control over physical computers
independently of their operating systems.

Its combination of KVM-over-IP, virtual media,
ATX power management, serial console access,
networking expansion and multi-host capabilities
makes it a particularly versatile remote-management
component.

The V4 Plus is selected for consideration specifically
because its expanded hardware interfaces provide
more infrastructure possibilities than a basic
remote KVM implementation.

It is not being assigned to a specific deployment
stage yet.

## References

- Product: https://pikvm.org/products/
- Documentation: https://docs.pikvm.org/
- GitHub: https://github.com/pikvm/
- PiKVM Switch: https://docs.pikvm.org/
