# Week 8 — LP Vault: структура и PDA

**LP Vault** — учебный пул ликвидности на Solana (Anchor 1.1). Пользователи сдают токен в общую казну (`Treasury`) и получают LP-токены — квитанцию на свою долю. Позже казна сама торгует и размещает ликвидность в Raydium CLMM.

## Задание недели
Каркас программы: казна, резерв, LP-токен и учётная запись участника. Деплой в devnet.

- `open_treasury` — админ один раз на mint создаёт `Treasury`, `reserve_a` и `lp_mint`. Повторный вызов падает: PDA уже занят.
- `register_member` — участник создаёт свою запись `Member`. Вторая запись для того же кошелька невозможна по той же причине.

## Devnet
| | |
|---|---|
| Программа | [`HKYpREVA…`](https://explorer.solana.com/address/HKYpREVAF7cpu4N2n1bvrkGNu5KEYFp8KwPbCbveNucR?cluster=devnet) |
| Тестовый токен | [`EdmccUkX…`](https://explorer.solana.com/address/EdmccUkXwbwToHKrJ8SwuPfHy4i6bZC7TWmaQQ9f3DpQ?cluster=devnet) |
| Treasury | [`2xZzgKJi…`](https://explorer.solana.com/address/2xZzgKJiAcubVkgAovhkESusdhriYhe3dBWyzV1hJ2Gq?cluster=devnet) |
| reserve_a | [`CE2n1iE6…`](https://explorer.solana.com/address/CE2n1iE6Wm1zUB9MqVpDAVQM8cjdfu37XVeHH8TQ5vtG?cluster=devnet) |
| lp_mint | [`vXUqoc74…`](https://explorer.solana.com/address/vXUqoc74DHpvV8fJUVabNCu7pqoeXvk4jrrvvUhyCV4?cluster=devnet) |
| Member (мой) | [`ANdYBenr…`](https://explorer.solana.com/address/ANdYBenrxkKCBhThzKSShYXtpvEqBzabc3DxWWsQdUyF?cluster=devnet) |
| `open_treasury` | [tx](https://explorer.solana.com/tx/3ihdAwowa7wc4gM7uVy9HYGZvEDm8bG45nna84iDP69RmYi922yYDPH2FeG5eqmixfkyUawYDRkdQHif6wfwwoP5?cluster=devnet) |
| `register_member` | [tx](https://explorer.solana.com/tx/4dbnK4xicAa4v33sifdPQ4KwLbwjm2jd2ut1hRoYHrGVVe5XpNAfjNjfopq5b5WQsnzuDTpSP3R7DVUmgsKrNksF?cluster=devnet) |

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

## Тесты (`tests/lp_vault.ts`)
4 passing: создание казны, повторное создание → ошибка, две записи участников, повторная запись → ошибка.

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
