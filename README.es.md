# ara1911 · Rice and Grains Guide

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Proporciones de agua, cocción y reposo para arroz y granos.**

## Qué hace

Da volumen de agua, tiempo de cocción, reposo, rendimiento cocido y porciones para jazmín, basmati, integral, arborio, quinoa y arroz salvaje según el método (absorción, arrocera o método de la pasta).

## Demo (determinista, sin conexión)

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

![Captura de la interfaz](assets/print.png)

Gráfico generado por la propia herramienta (`./bin/ara1911 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1911 serve        # http://127.0.0.1:19110
./bin/ara1911 --version
make check
```

Luego abre la dirección impresa (solo 127.0.0.1). La interfaz es trilingüe: inglés por defecto, con selector PT/ES y preferencia guardada.

## API local

| Endpoint | Description |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1911","porta":19110}` |
| `GET /api/demo` | deterministic demo result |
| `POST /api/rice` | main calculation, JSON body like `exemplo/rice.json` |

Todos los endpoints son JSON local; nada sale de tu máquina.

## Pruebas

```bash
make check
```

Las pruebas cubren los cálculos del núcleo, validación, determinismo del gráfico, la página trilingüe (mismas claves i18n en EN/PT/ES) y los tres README.

## Privacidad

Local-first: escucha solo en 127.0.0.1, cero dependencias, sin CDN, sin telemetría, sin red externa.

## Límites honestos

Proporciones iniciales para ollas caseras: la edad del grano, el sellado y la cocina cambian el resultado; ajusta tras la primera tanda. Enfría rápido el arroz sobrante, refrigera y recalienta bien; no lo dejes a temperatura ambiente. No sustituye a una autoridad de seguridad alimentaria.

## Licencia

MIT © 2026 allyxzs. Parte de la familia ARA (19xx — Comida, Sabor y Orígenes).
