# Неделя 15 — LP Vault: Demo Day

Итоговый продукт курса: treasury на Solana, который принимает токены, выдаёт доли и размещает средства в пуле Raydium CLMM, плюс сайт с подключением кошелька. Всё работает в **devnet**.

## Для Demo Day

| | |
|---|---|
| Сценарий демо на 5–7 минут | [docs/demo-script.md](docs/demo-script.md) |
| Вопросы и ответы для защиты | [docs/qa.md](docs/qa.md) |
| Полный сценарий Raydium в devnet (все ссылки) | `devnet-week13.json` |

## Что умеет сайт (`app/`)

- **Подключение кошелька** через Solana Wallet Adapter: Phantom, Solflare, Backpack (сеть Devnet).
- **Состояние казны прямо из блокчейна**: цена одной доли (`assets / lp_supply`), сколько внесено, режим «обычный / в рынке».
- **Где лежат деньги** — полоса: TOKEN_A в treasury, TOKEN_B в treasury и оценка того, что сейчас в позиции Raydium.
- **Цена пула Raydium** — читается из аккаунта пула (`sqrt_price_x64`) без SDK, и NFT позиции treasury со ссылкой в Explorer.
- **Мой счёт**: создать карточку → внести TOKEN_A (сайт показывает, сколько выйдет lp) → вернуть lp и забрать TOKEN_A (или «Всё»). Пока средства в рынке, кнопки выключены, и программа тоже ответит `Deployed`.
- **Админ** видит кнопку `resync`. Swap и позиции администратор запускает скриптом `scripts/raydium-devnet.ts` (неделя 13).
- Ошибки программы показываются по-человечески: код и сообщение (`ZeroAmount`, `Deployed`, …) + ссылка на транзакцию.
- Адаптив до мобильного, видимый фокус с клавиатуры, учёт `prefers-reduced-motion`.

По умолчанию открывается демо-казна недели 13 (TOKEN_A [`9YQWnoY1…`](https://explorer.solana.com/address/9YQWnoY1NdeXbBGHzdpX6KLXXBy86mLVheuCeK18oqCm?cluster=devnet), пул [`C4MNep1B…`](https://explorer.solana.com/address/C4MNep1BFBWjwiX9xwop49bHhA5apdjJxEtDCDDCebPS?cluster=devnet)). Любой другой treasury: `?mint=<TOKEN_A>`.

## Запуск

```bash
npm install
npm run web        # http://localhost:5173
```

Свой RPC (если публичный отвечает 429): `VITE_RPC=https://... npm run web`.

## Тесты

| Что | Как | Результат |
|---|---|---|
| Программа: treasury, карточки, депозит, вывод, ошибки | `npm test` (локальный валидатор) | 13 passing |
| Unit-тесты формул lp | `cargo test` | 3 passing |
| Raydium: swap, slippage, позиция, комиссии, ребалансировка | `scripts/raydium-devnet.ts` на devnet | все шаги прошли, ссылки в `devnet-week13.json` |

## Структура

```
programs/lp_vault/src/
  lib.rs                 точки входа программы
  state.rs               Treasury, Member, seeds
  error.rs               ошибки
  raydium.rs             CPI в Raydium CLMM (swap_v2, open/decrease/close position)
  instructions/          open_treasury, register_member, deposit, withdraw, market (недели 12–13)
tests/lp_vault.ts           тесты недель 8–10
scripts/devnet.ts        сценарий недель 8–10 на devnet
scripts/create-pool.ts   неделя 11: токены, пул и позиция Raydium
scripts/raydium-devnet.ts недели 12–13: swap, позиция, комиссии, ребалансировка
app/                     сайт (Vite + React + Wallet Adapter)
```

Программа в devnet: [`HKYpREVA…`](https://explorer.solana.com/address/HKYpREVAF7cpu4N2n1bvrkGNu5KEYFp8KwPbCbveNucR?cluster=devnet). Ключи (`*-keypair.json`, `id.json`) в репозиторий не попадают.
