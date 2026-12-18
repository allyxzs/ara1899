<p align="center"><img src="assets/demo.gif" alt="ARA 1899 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1899 logo" width="120"></p>

# ARA 1899 — Central de Transporte

**A estação de baldeação da família 18xx — 99 agentes de transporte e viagens, uma busca.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1899/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1899 cataloga os 99 agentes da família 18xx (ara1800–ara1898) com nome, função e linguagem do plano da família. Busque por texto, filtre por linguagem (Go 25 · TypeScript 25 · Python 25 · Rust 24), veja contadores por linguagem e salte para cada repositório no GitHub.

- Herói anéis de baldeação
- Busca ao vivo + pílulas de filtro por linguagem, contadores por linguagem
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI catalog/demo/grafico/serve + API JSON local

## Interface

![ARA 1899](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1899 demo
./bin/ara1899 catalog exemplo/catalog.json
./bin/ara1899 grafico assets/grafico.svg
./bin/ara1899 serve   # http://127.0.0.1:18990
make check
```

## Demo determinística

```text
ARA 1899 — Central Transport Hub (demo, 2026-12-18)
- ara1800 Roteirista de Rotas · Ônibus Urbano    Go          planeja rotas e alternativas de ônibus na cidade
- ara1801 Bus Stop Departure Board               TypeScript  departure board planner with headways and first/last bus notes
- ara1802 Metro Line Planner                     Python      metro lines, transfers and travel-time planner
- ara1803 Train Journey Planner                  Rust        intercity train journey planner with connections and buffers
- ara1804 Commute Cost Calculator                Go          compare commute modes by cost, time and comfort
- ara1805 Bike Commute Planner                   TypeScript  bike commute route, gear and arrival planner
- ara1806 Walking Route Planner                  Python      walking routes with shade, safety and rest stops
- ara1807 Car Trip Fuel Calculator               Rust        fuel, tolls and total cost calculator for car trips
- ara1808 EV Charging Trip Planner               Go          electric vehicle charging stops and range planner
- ara1809 Road Trip Itinerary Builder            TypeScript  road trip day-by-day itinerary with stops and driving limits
- ara1810 Flight Layover Planner                 Python      layover time, terminal changes and risk planner
- ara1811 Airport Transfer Planner               Rust        airport transfer options by time, cost and luggage
- ... and 87 more
99 agents shown · catalog 99 (1800-1898) · Go 25 · TypeScript 25 · Python 25 · Rust 24
```

## Entrada de exemplo

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | verificação de saúde |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/search` | buscar no catálogo |

## Testes

```bash
make check
```

Testes de integração Rust confirmam exatamente 99 entradas no catálogo (1800–1898), contadores por linguagem, busca por texto/linguagem, a página trilíngue e os três READMEs.

## Privacidade

Roda só em `127.0.0.1:18990`. Sem rede externa, sem CDN, sem telemetria, sem contas. Seus dados nunca saem da sua máquina.

## Limites honestos

A central cataloga nomes, funções e linguagens do plano da família e linka para fora; ela não executa, atualiza nem garante os 99 agentes. Cada agente é local-first e documenta os próprios limites.

## Licença

MIT — veja [LICENSE](LICENSE).
