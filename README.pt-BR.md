# ARA 1871 · Road Safety Trip Checklist

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1871 Road Safety Trip Checklist demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1871 logo" width="96" align="left">

**Pneus, freios, luzes, fluidos, descanso — inspecione antes de precisar do triângulo.**

Inspecione a prontidão do veículo a partir de sulco dos pneus, pastilhas de freio, luzes funcionando, nível de fluidos e descanso do motorista; compare veículos fictícios e estime distância de parada a 90 km/h e quilômetros até a revisão dos freios. Tudo roda na sua máquina: sem conta, sem telemetria, sem rede externa, zero dependências (só biblioteca padrão).

<br clear="left">

![A página dashboard escura premium.](assets/print.png)

## O que faz

- Pontuação 0-100 com faixa (excelente / bom / atenção / arriscado), pontos por componente, recomendações para componentes fracos e dois números-chave derivados.
- Página trilíngue — interface completa em inglês (padrão), português e espanhol, seletor EN/PT/ES visível, preferência salva em `localStorage`, layout mobile seguro nos três.
- UI: warning triangle road (accent `#fb923c`), dark glass dashboard, big numbers, pills — its own layout, no shared skeleton.

- **Sulco dos pneus** (`tireTreadMm`, mm, 0-12, 25 pts) — Troque os pneus antes de o sulco chegar a 1,6 mm.
- **Espessura das pastilhas** (`brakePadMm`, mm, 0-20, 25 pts) — Revise os freios antes de as pastilhas chegarem a 3 mm.
- **Luzes funcionando** (`lightsWorking`, lights, 0-12, 20 pts) — Conserte todas as lâmpadas antes de trecho noturno.
- **Nível de fluidos** (`fluidLevelPct`, %, 0-100, 15 pts) — Complete óleo, arrefecimento e água do limpador.
- **Descanso do motorista** (`driverRestHours`, h, 0-16, 15 pts) — Durma 8 h antes de um dia longo de estrada.

![Pontuações da demo, geradas pelo próprio agente (comando `grafico`, determinístico byte a byte).](assets/grafico.svg)

## Exemplo real (demo determinística)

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

Analise seus próprios valores a partir de um arquivo JSON (veja `exemplo/entrada.json`):

```console
./bin/ara1871 inspect exemplo/entrada.json
```

## Como rodar

```console
./bin/ara1871 serve
```

Depois abra http://127.0.0.1:18710 — Rust, standard library only, zero dependencies.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1871","porta":18710}`
- `GET /api/demo` → fictional demo items, scores and summary (deterministic, offline).
- `POST /api/inspect` → JSON with the fields above; returns score, band, components, recommendations and derived numbers. Invalid values return `400` with an error code.

## Testes

```console
make check
```

## Privacidade

Tudo roda na sua máquina: sem conta, sem telemetria, sem rede externa, zero dependências (só biblioteca padrão). The server binds only to `127.0.0.1:18710`.

## Limites honestos

A pontuação de uma lista nunca substitui a inspeção de um mecânico habilitado nem as regras oficiais de segurança veicular — se algo parecer errado, não dirija.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
