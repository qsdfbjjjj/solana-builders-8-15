# Week 9 — LP Vault: депозит и выпуск LP

**LP Vault** — учебный пул ликвидности на Solana (Anchor 1.1). Пользователи сдают токен в общую казну (`Treasury`) и получают LP-токены — квитанцию на свою долю. Позже казна сама торгует и размещает ликвидность в Raydium CLMM.

## Задание недели
`deposit(amount)`: участник переводит токены в `reserve_a`, программа выпускает ему LP-токены.

Сколько LP выдать:
- казна пустая (`lp_supply = 0`) → 1 : 1, `lp = amount`;
- иначе → пропорционально, `lp = amount × lp_supply / assets` (u128, округление вниз).

После перевода и `mint_to` обновляются `assets`, `lp_supply` и запись `Member` (`contributed`, `lp`).
Ошибки: `ZeroAmount` (сумма 0), `LpTooSmall` (вышло бы 0 LP), `MathOverflow`; без `Member` — `AccountNotInitialized`.

`mint_to` подписывает PDA `Treasury` через `CpiContext::new_with_signer` с seeds `["treasury", mint, bump]`.

## Devnet
| | |
|---|---|
| Программа | [`HKYpREVA…`](https://explorer.solana.com/address/HKYpREVAF7cpu4N2n1bvrkGNu5KEYFp8KwPbCbveNucR?cluster=devnet) |
| Тестовый токен | [`2uC185aS…`](https://explorer.solana.com/address/2uC185aSypR4vnFAS68kExkDo6FqiPqFoxewYUgWFv6h?cluster=devnet) |
| Treasury | [`9qnKoz3b…`](https://explorer.solana.com/address/9qnKoz3bdgEBpiHCi34hKXb4obyR2DvNLeH1nrmMdkfS?cluster=devnet) |
| reserve_a | [`6Vw8mBzD…`](https://explorer.solana.com/address/6Vw8mBzDiSxmM3SEMmWoU2qw8rSpbuS3G96o33UCUwNM?cluster=devnet) |
| lp_mint | [`5fHNvefY…`](https://explorer.solana.com/address/5fHNvefYNvfQ2C6DvXoEd6pXwjjcdof3hMv8PzknW7Gi?cluster=devnet) |
| Member (мой) | [`FPaVAZJJ…`](https://explorer.solana.com/address/FPaVAZJJgJadKRCSr3rBY7oTP2Z5ZkgTPbYwkV1a4UzU?cluster=devnet) |
| `open_treasury` | [tx](https://explorer.solana.com/tx/3qc7g8SRsud7NfEbNyqWyiEduCtaFgzzkR4vQVHu3VukjLBbW6HygbLnqi8NQuVqv6ZyEqP4aL9m1GpAtXas3Wub?cluster=devnet) |
| `register_member` | [tx](https://explorer.solana.com/tx/3mu4LbhcEcGJcwPciaUVaCp1j9VVPg6pqxMj2x2YFzSWiDZRWVavyvsiuMd7QYsRazAc7jq5cm31u4GE1MgfH1SW?cluster=devnet) |
| `deposit(100)` | [tx](https://explorer.solana.com/tx/3tjSL5vwc6Vy9NDazpbwi8WiMyfnL2y9KRHTbLE7GSELVpvECSnWqjBZnB3sTGiL4yijgBNpCv3UuJJ7fu1SrwYm?cluster=devnet) |

Состояние после депозита: `assets = 100`, `lp_supply = 100` (первый депозит, курс 1 : 1).

## Аккаунты программы

```
 admin ──open_treasury──►  Treasury            PDA ["treasury", mint]
                           │ assets, lp_supply, admin
           ┌───────────────┴───────────────┐
           ▼ authority                     ▼ mint authority
   reserve_a  PDA ["reserve_a", mint]   lp_mint  PDA ["lp_mint", mint]
   (токены пользователей)               (LP-токен, 6 знаков)

 user  ──register_member──► Member     PDA ["member", treasury, user]
                            contributed, lp
```

| Аккаунт | Seeds | Кто распоряжается | Данные |
|---|---|---|---|
| `Treasury` | `treasury`, mint | программа | админ, mint, адреса резерва и LP-токена, `assets`, `lp_supply` |
| `reserve_a` | `reserve_a`, mint | PDA `Treasury` | сданные токены |
| `lp_mint` | `lp_mint`, mint | PDA `Treasury` | LP-токен |
| `Member` | `member`, treasury, user | программа | `contributed` — сколько внесено, `lp` — сколько LP на руках |

Резерв и LP-токен подчинены PDA без приватного ключа: вывести токены или напечатать LP можно только через инструкции программы. Адрес `Member` считается из кошелька пользователя, поэтому список участников хранить не нужно.

## Тесты
8 passing: всё из недели 8 + Алиса 100 → 100 LP, Боб 50 → 50 LP, депозит без записи и депозит 0 падают.

## Как проверить

```bash
npm install
anchor build
npm test                                   # локальный валидатор
anchor deploy --provider.cluster devnet
ANCHOR_PROVIDER_URL=https://api.devnet.solana.com ANCHOR_WALLET=<путь к keypair> npm run devnet
```

`npm run devnet` создаёт новый тестовый токен, проходит сценарий недели и сохраняет ссылки в `devnet-result.json`.
Ключи (`*-keypair.json`, `id.json`) в git не попадают — см. `.gitignore`.
