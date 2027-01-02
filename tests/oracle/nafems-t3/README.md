# NAFEMS T3 one-dimensional transient heat transfer (hex20)

A bar 0.1 m long at 0 °C; from t = 0 the end B is held at 100 sin(πt / 40) °C and A at 0 °C. k = 35 W/(m·K), c = 440.5 J/(kg·K),
ρ = 7200 kg/m³. Crank–Nicolson, increments of 0.25 s.

**The units are kelvin and 0 K stands for 0 °C.** The equation is linear, so the zero does not matter to it, but an amplitude
multiplies a prescribed temperature in kelvin: typed in °C the same model gives 13.4 °C (#2424).

| T at 0.08 m, elements along the bar: | 5 | 10 | 20 |
|---|---|---|---|
| `tet4` | 43.27 | 38.38 | 37.23 |
| `hex8` | 41.00 | 37.45 | 36.80 |
| `wedge6` | 42.15 | 37.92 | 37.01 |
| `tet10` | 35.24 | 36.43 | 36.58 |
| `hex20` | 36.38 | **36.59** | 36.60 |
