# ExpressLRS (ELRS) Radio-Control Receiver

## Introduction
ExpressLRS is the selected radio-control link protocol for the FPV aircraft.

The exact receiver manufacturer and model have not yet been specified.

## Equipment role
The aircraft-side receiver obtains control commands from the RadioMaster TX16S MK3 MAX configured for a compatible ELRS link.

## Selection status
Protocol selected: **ExpressLRS (ELRS)**.

The following details remain unspecified:

- Receiver manufacturer and model.
- Frequency band (2.4 GHz or sub-GHz).
- Antenna arrangement.
- Connector.
- Firmware target.

Do not substitute an assumed receiver model.

## Compatibility requirements
Match the receiver band and firmware major version to the transmitter/module.

Confirm:

- UART or other flight-controller connection.
- Required power voltage.
- Antenna connector.
- Telemetry support.
- Physical installation space.

## Setup and safety checks

1. Bind the receiver.
2. Configure the flight-controller serial receiver protocol as required.
3. Map channels.
4. Configure a safe failsafe.
5. Test failsafe behavior with propellers removed.
6. Verify antenna placement and link quality before flight.

## Reference
https://www.expresslrs.org/
