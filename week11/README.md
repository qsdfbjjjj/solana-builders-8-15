# Week 11 — Raydium CLMM: свой пул и позиция

**LP Vault** — учебный пул ликвидности на Solana (Anchor 1.1). Пользователи сдают токен в общую казну (`Treasury`) и получают LP-токены — квитанцию на свою долю. Позже казна сама торгует и размещает ликвидность в Raydium CLMM.

## Задание недели
Выпустить два тестовых токена, создать для них CLMM-пул Raydium в devnet и открыть позицию со своего кошелька. Программа LP Vault не меняется (код недель 8–10 в репозитории).

## Devnet
| | |
|---|---|
| TOKEN_A | [`54qjR7wb…`](https://explorer.solana.com/address/54qjR7wbZygZEE223pVWuK32TFi9hhL5fEZETERjjyvQ?cluster=devnet) |
| TOKEN_B | [`H1B9qs3i…`](https://explorer.solana.com/address/H1B9qs3iKxybjR9Bv48jj3nFxvLavyxhBxdbPWvSKMAV?cluster=devnet) |
| Пул Raydium CLMM | [`FuuV9v6R…`](https://explorer.solana.com/address/FuuV9v6RtCNKX2TpcSPAABxBb322RaxNkp6xrun17F2q?cluster=devnet) |
| AMM config (fee 0.25 %, tick spacing 60) | [`CD4aJtX1…`](https://explorer.solana.com/address/CD4aJtX11cqTCAc83nxSPkkh5JW2yjD6uwHeovjqQ1qu?cluster=devnet) |
| NFT позиции | [`HdMKuLyz…`](https://explorer.solana.com/address/HdMKuLyzoxXsfo3BXHegArLM9uBio2kLYgCEiJhdTfd5?cluster=devnet) |
| Personal position | [`83agNST3…`](https://explorer.solana.com/address/83agNST3AeEJHTKSXsAPESgFfYTBqf5VPD4sQre3kodD?cluster=devnet) |
| Создание пула | [tx](https://explorer.solana.com/tx/2WYAt9BU6KE2sGAa6QdEoDnHjS9zGuUbNV8A81RYKa8b7UX5puktvJvWEoZWwmMH532HKQgYuCpcwqFhWLXp59dh?cluster=devnet) |
| Открытие позиции | [tx](https://explorer.solana.com/tx/65XEgexGdsWUznHjLT3Pv9GMLLRyJBqmNZo8bHubz3eSTQ5Rs8As5MFxHbEtSMvN3YSU6T2os3d3vsJxKS6TMeMi?cluster=devnet) |
| Raydium CLMM program (devnet) | [`DRayAUgE…`](https://explorer.solana.com/address/DRayAUgENGQBKVaX8owNhgzkEDyoHTGVEGHVJT1E9pfH?cluster=devnet) |

Те же адреса лежат в `devnet-pool.json`, его читают скрипты недель 12–13.

## Цена и диапазон
- Цена пула: **1 TOKEN_A = 1 TOKEN_B** (задана при создании).
- Диапазон позиции: **0.85 – 1.15** (тики -1680 … 1440), ±15 % от цены. В позицию положено 100,000 TOKEN_A и столько же TOKEN_B.

Почему ±15 %. Цену двигаем только мы сами своими обменами. Узкий диапазон дал бы больше комиссий, но swap на неделях 12–13 легко вытолкнул бы цену наружу, и позиция перестала бы работать. Полный диапазон «0 – ∞» размазал бы ликвидность и сделал бы цену очень чувствительной даже к мелким обменам. ±15 % — запас под все обмены сценария при нормальной глубине.

## Коротко о механике
- **AMM** держит оба токена и считает цену по формуле; чем крупнее сделка, тем сильнее она двигает цену.
- **CLMM** — ликвидность в выбранном диапазоне. Пока цена внутри, позиция участвует в обменах и получает комиссию; вне диапазона она полностью в одном токене и простаивает.
- Позиция оформлена как **NFT**: у кого NFT, тот и владелец.
- Цена дискретна: тик *i* соответствует цене 1.0001^i, у этого пула шаг 60 тиков.

## Как повторить
```bash
npm install
solana config set --url devnet        # ~0.3 SOL
ANCHOR_WALLET=<путь к keypair> npm run create-pool
```
`scripts/create-pool.ts` (Raydium SDK v2): два токена по 2 000 000 → конфиг комиссий из API Raydium → пул с ценой 1 → позиция 0.85–1.15 → `devnet-pool.json`.
