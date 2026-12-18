# ARA 1871 · Road Safety Trip Checklist

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1871 Road Safety Trip Checklist demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1871 logo" width="96" align="left">

**Neumáticos, frenos, luces, fluidos, descanso — inspeccione antes de necesitar el triángulo.**

Inspeccione la preparación del vehículo según dibujo de neumáticos, pastillas de freno, luces funcionando, nivel de fluidos y descanso del conductor; compare vehículos ficticios y estime distancia de frenado a 90 km/h y kilómetros hasta el servicio de frenos. Todo funciona en su máquina: sin cuenta, sin telemetría, sin red externa, cero dependencias (solo biblioteca estándar).

<br clear="left">

![La página panel oscura premium.](assets/print.png)

## Qué hace

- Puntuación 0-100 con nivel (excelente / bueno / atención / arriesgado), puntos por componente, recomendaciones para componentes débiles y dos cifras clave derivadas.
- Página trilingüe — interfaz completa en inglés (predeterminado), portugués y español, selector EN/PT/ES visible, preferencia guardada en `localStorage`, diseño móvil seguro en los tres.
- UI: warning triangle road (accent `#fb923c`), dark glass dashboard, big numbers, pills — its own layout, no shared skeleton.

- **Dibujo de neumáticos** (`tireTreadMm`, mm, 0-12, 25 pts) — Cambie neumáticos antes de llegar a 1,6 mm.
- **Grosor de pastillas** (`brakePadMm`, mm, 0-20, 25 pts) — Revise frenos antes de que las pastillas lleguen a 3 mm.
- **Luces funcionando** (`lightsWorking`, lights, 0-12, 20 pts) — Repare todas las luces antes de un tramo nocturno.
- **Nivel de fluidos** (`fluidLevelPct`, %, 0-100, 15 pts) — Complete aceite, refrigerante y limpiaparabrisas.
- **Descanso del conductor** (`driverRestHours`, h, 0-16, 15 pts) — Duerma 8 h antes de un día largo de carretera.

![Puntuaciones de la demo, generadas por el propio agente (comando `grafico`, determinista byte a byte).](assets/grafico.svg)

## Ejemplo real (demo determinista)

```console
$ ./bin/ara1871 demo
ARA 1871 Road Safety Trip Checklist — demo (fictional data, 2026-12-18)
Items: 6 · Average: 57.28/100 · Best: Weekend SUV (97.22) · Worst: Tired Sedan (6.7)
Bands: excellent 2 · good 1 · watch 0 · risky 3
  Family Hatch — 93.19 excellent
  Old Pickup — 23.69 risky
  City Compact — 75.71 good
  Delivery Van — 47.17 risky
  Weekend SUV — 97.22 excellent
  Tired Sedan — 6.7 risky
Recommendations for worst: tireTreadMm, brakePadMm, lightsWorking, fluidLevelPct, driverRestHours
```

Analice sus propios valores desde un archivo JSON (vea `exemplo/entrada.json`):

```console
./bin/ara1871 inspect exemplo/entrada.json
```

## Cómo ejecutar

```console
./bin/ara1871 serve
```

Luego abra http://127.0.0.1:18710 — Rust, standard library only, zero dependencies.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1871","porta":18710}`
- `GET /api/demo` → fictional demo items, scores and summary (deterministic, offline).
- `POST /api/inspect` → JSON with the fields above; returns score, band, components, recommendations and derived numbers. Invalid values return `400` with an error code.

## Pruebas

```console
make check
```

## Privacidad

Todo funciona en su máquina: sin cuenta, sin telemetría, sin red externa, cero dependencias (solo biblioteca estándar). The server binds only to `127.0.0.1:18710`.

## Límites honestos

La puntuación de una lista nunca sustituye la inspección de un mecánico habilitado ni las normas oficiales de seguridad vial — si algo parece mal, no conduzca.

## Licencia

MIT — vea [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
