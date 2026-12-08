# Embassy STM32F446RE

This firmware targets the NUCLEO-F446RE. It blinks the onboard LD2 LED on PA5
and prints a defmt message every two seconds.

Install `probe-rs` and connect the board through its ST-LINK USB port. Then run:

```sh
cargo run --release
```
