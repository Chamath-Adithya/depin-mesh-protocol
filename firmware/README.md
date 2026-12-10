# ESP32-S3 bench test plan

Status: planned. Firmware, flashes, and measurements remain pending.

## Build a passive prototype

- Start with two ESP32-S3-DevKitC-1 boards, two SHT45 breakout sensors and an
  independently calibrated temperature reference. Add a third board and sensor
  for the shared-domain trial. Record board revision, sensor lot, I2C wiring,
  firmware commit, SDK version, reference certificate and uncertainty, and
  placement. Use the board and sensor vendors' electrical limits.
- Use one USB serial link per board. Have the host generate a fresh random
  32-byte challenge per window and send it with the configured context. Each
  board checks sensor CRC, captures one sample after receiving the challenge,
  converts to millidegrees with a documented rounding rule, and signs the
  [preview frame](../docs/RESEARCH-PREVIEW.md). Use disposable test keys, provision
  one recorded public key per board, and verify byte compatibility against the
  OpenSSL frame first. Log invalid samples as missing. Use passive sensors.
- Record host monotonic send, receipt and closing ticks, the frame and sensor raw
  values, and a time-aligned reference reading. A proposed starting window is
  five seconds after challenge issuance, with sampling only after the reference
  holds steady for 60 seconds. Log sensor drift and sample-to-reference timing.
  Secure boot configuration and hardware-bound signing are later and separate
  work. An ESP32 secure boot check alone cannot validate sensor readings.

## Collect labelled trials

1. Use a 20.0 °C target and ±0.5 °C policy. Combine reference, placement, and
   timing uncertainty into an interval. Label a window true if the interval is
   wholly inside the band and false if wholly outside. Mark boundary-overlap
   windows inconclusive before reading verifier outcomes.
2. Pilot at least 30 classified windows per condition over multiple sessions.
   Plan steady in-band, steady out-of-band, single-sensor disagreement, shared
   sensor placement or power-domain dependency, and loss or delayed delivery.
   Use disjoint true and false windows for the conditions where both are
   possible. Swap sensors and positions between sessions. Record shared room,
   reference, firmware and operator dependencies even across separate boards.
3. Exercise duplicate delivery, old challenges, reboot during a pending window,
   CRC failure and missing data on the isolated bench. Confirm the invalid
   inputs cause the specified rejection or abstention. Compare signed payloads
   with the reference implementation.
4. Compare threshold-by-domain against threshold-by-key using the same inputs.
   Report `Valid / false windows`, `Invalid / true windows`,
   `(Unknown + Contested) / classified windows`, and batch errors and missing
   frames separately with denominators. Report label exclusions and uncertain
   windows. Give per-session results and account for clustered windows before
   treating counts as independent. Report latency percentiles and resource usage
   with measurement method, toolchain, workload and raw logs.

Completion requires a buildable firmware commit, byte-level interop, repeated
traces and a complete uncertainty budget. An external lab should reproduce the
trials and review domain assumptions before any physical performance claim.

- [Espressif ESP32-S3-DevKitC-1 board guide](https://docs.espressif.com/projects/esp-idf/en/v5.1.2/esp32s3/hw-reference/esp32s3/user-guide-devkitc-1.html)
- [Sensirion SHT4x datasheet](https://sensirion.com/media/documents/33FD6951/6A7C10A0/HT_DS_Datasheet_SHT4x_V7.3.pdf)
- [Espressif Secure Boot v2 guide](https://docs.espressif.com/projects/esp-idf/en/stable/esp32s3/security/secure-boot-v2.html)
