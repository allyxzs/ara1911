# ara1911 · Rice and Grains Guide

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Proporções de água, cozimento e descanso para arroz e grãos.**

## O que faz

Informa volume de água, tempo de cozimento, descanso, rendimento cozido e porções para jasmim, basmati, integral, arbóreo, quinoa e arroz selvagem por método (absorção, panela elétrica ou método da massa).

## Demo (determinística, offline)

```bash
./bin/ara1911 demo
./bin/ara1911 rice exemplo/rice.json
```

```json
{
  "grain": "jasmine",
  "method": "absorption",
  "dry_cups": 2,
  "ratio": 1.25,
  "water_ml": 600,
  "cook_min": 18,
  "rest_min": 10,
  "cooked_cups": 6,
  "servings": 8,
  "warnings": []
}
```

![Print da interface](assets/print.png)

Gráfico gerado pela própria ferramenta (`./bin/ara1911 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1911 serve        # http://127.0.0.1:19110
./bin/ara1911 --version
make check
```

Depois abra o endereço impresso (só 127.0.0.1). A interface é trilíngue: inglês padrão, com seletor PT/ES e preferência salva.

## API local

| Endpoint | Description |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1911","porta":19110}` |
| `GET /api/demo` | deterministic demo result |
| `POST /api/rice` | main calculation, JSON body like `exemplo/rice.json` |

Todos os endpoints são JSON local; nada sai da sua máquina.

## Testes

```bash
make check
```

Os testes cobrem os cálculos do núcleo, validação, determinismo do gráfico, a página trilíngue (mesmas chaves i18n em EN/PT/ES) e os três READMEs.

## Privacidade

Local-first: escuta só em 127.0.0.1, zero dependências, sem CDN, sem telemetria, sem rede externa.

## Limites honestos

Proporções iniciais para panelas domésticas: idade do grão, vedação e fogão mudam o resultado — ajuste após a primeira leva. Resfrie sobras de arroz rápido, refrigere e reaqueça bem; não deixe arroz cozido em temperatura ambiente. Não substitui autoridade de segurança alimentar.

## Licença

MIT © 2026 allyxzs. Parte da família ARA (19xx — Comida, Sabor & Origens).
