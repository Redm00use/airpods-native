# Установка (для разработчиков)

Установщика в один шаг пока нет. В коде остались значения конкретной машины,
заменённые здесь на заглушки, поэтому без правок проект не заработает.

## Нужно

- Fedora с GNOME, BlueZ, PipeWire, WirePlumber;
- `python3-gobject`, `pipewire-utils`, `pulseaudio-utils`;
- Rust версии из `provider/rust-toolchain.toml`;
- AirPods, уже сопряжённые с компьютером.

## Что заменить на своё

| Заглушка | Где | Что это |
|---|---|---|
| `AA:BB:CC:DD:EE:FF`, `AA_BB_CC_DD_EE_FF` | `panel/`, `wireplumber/` | Bluetooth-адрес ваших AirPods |
| `11:22:33:44:55:66` | `panel/` | адрес вашего Bluetooth-адаптера |
| `/home/USER` | `core/src/managed_provider.rs`, `systemd/` | ваша домашняя папка |

Служба читает адреса адаптера и наушников из
`~/.local/state/airpods-native/automatic-pair` (две строки или через пробел: адаптер, наушники).

## Сборка

```bash
cd provider && PLASMAPODS_PRIVATE_TRIAL_BUILD=1 cargo build --release --locked --bin plasmapods --features lab-combined-control
```

После сборки имя и SHA-256 получившегося файла нужно вписать в
`core/src/managed_provider.rs`, затем:

```bash
cd core && cargo build --release --locked
```

## Размещение файлов

| Откуда | Куда |
|---|---|
| `session/{session,routing,intent_game,mpris_local}.py` | `~/.local/lib/airpods-native/` |
| собранный `airpods-native-core` | `~/.local/state/airpods-native/airpods-native-core-0.2.44-6-continuous` |
| собранный `plasmapods` | `~/.local/state/airpods-native/controls-<первые 12 знаков SHA-256>`, ссылка `paired-proximity` на него |
| `wireplumber/airpods-guard.lua` | `~/.local/share/wireplumber/scripts/` |
| `wireplumber/90-airpods-guard.conf` | `~/.config/wireplumber/wireplumber.conf.d/` |
| `systemd/*.service` | `~/.config/systemd/user/` |
| `gnome-extension/` | `~/.local/share/gnome-shell/extensions/airpods-native@local.fedora/` |

Для службы наблюдателя нужна переменная `AIRPODS_AUTO_PAIR=1`.

Эта инструкция составлена по рабочей установке и **на чистой системе не проверялась**.

## Тесты

```bash
python3 -B -m unittest discover -s session
```

```bash
wireplumber/test_guard.sh
```
