# Flight Cards 0.1.0

A private experimental app for ClearWave beta.11 on the UV-K5(8) V3. It listens to VHF ACARS data bursts. Reception depends on aircraft traffic, local channel use, antenna and the radio's AM audio path. Silence is intentional. The app does not use a network, calculate positions or display live radar. Do not rely on it for navigation or safety.

Open **Apps → Test a local app** in Lab and choose the trusted Flight Cards package. Once installed, open **M 5 → Flight Cards** on the radio.

- **Side 1** starts or stops scanning. The app listens for 12 seconds per channel and stops on a valid message. A single receiver can miss bursts on other channels.
- **✱** steps through 131.725, 131.525, 131.825, 131.550, 130.025 and 129.125 MHz. A different radio frequency between 118 and 136.975 MHz at launch replaces the last preset.
- **Up / Down** browse the four most recent cards. **M** returns to the latest card and stops scanning.
- **EXIT** restores the radio and clears the in-memory cards.

The header shows the selected receiver frequency, card number and message label. A past card can refer to a different frequency. The app displays an aircraft address, flight identifier when present in a standard downlink and up to 60 printable message characters. Dashes indicate no flight identifier. Some messages are abbreviated, encoded or empty. The preview uses synthetic data. Respect local reception and privacy rules.

## Development

The native package uses the API 2 receiver and ADC. One fixed receive-only GPIO bus transaction selects AM audio on the V3 because API 2 leaves audio muted on an AM retune. It leaves the speaker off. Hardware and protocol references were Fusion v7.0.0 App/driver/bk4829.c, App/driver/bk4819.h and App/apps/acarsrx, including its independent test waveform generator. No Fusion executable or assets are packaged. The memory helpers are from ClearWave firmware/native/src/memory.s.

The decoder measures the two MSK tones with a lagged sample correlation at 19.2 kHz. A timing loop follows symbol transitions. It checks sync, odd parity and the complete 16-bit block check before displaying a card. It does not repair errors or assemble multi-block messages. Tests use synthetic audio. Actual sample timing, reception and decoding on the physical unit are pending.

Run tools/test_flight_cards.py with the ARM bench Python after building the apps. Repeat with --transmit for the alternate virtual image. The test only runs simulated hardware.
