# Week 10 — LP Vault: вывод через CPI

**LP Vault** — учебный пул ликвидности на Solana (Anchor 1.1). Пользователи сдают токен в общую казну (`Treasury`) и получают LP-токены — квитанцию на свою долю. Позже казна сама торгует и размещает ликвидность в Raydium CLMM.

## Задание недели
`withdraw(lp)`: участник сжигает LP и получает свою часть резерва: `tokens = lp × assets / lp_supply`.

## Devnet
| | |
|---|---|
| Программа | [`HKYpREVA…`](https://explorer.solana.com/address/HKYpREVAF7cpu4N2n1bvrkGNu5KEYFp8KwPbCbveNucR?cluster=devnet) |
| Тестовый токен | [`2xX3Tnn8…`](https://explorer.solana.com/address/2xX3Tnn8YP9EbXTdG89hUh7mmPvyhombFoKF73jnqnEz?cluster=devnet) |
| Treasury | [`AGbUrF2V…`](https://explorer.solana.com/address/AGbUrF2VywdUxt5tSwFy7LC1UyNoPoNLDjYc7zZr6mE?cluster=devnet) |
| reserve_a | [`JE2hbA3j…`](https://explorer.solana.com/address/JE2hbA3jw6hYg1ufa8ywbX9psUChXNoAqoQHSF9i8Zep?cluster=devnet) |
| lp_mint | [`GkXU7LBD…`](https://explorer.solana.com/address/GkXU7LBDRJXXeGHm35S2nWAARNiSDaSWqUd7APwiv2wG?cluster=devnet) |
| Member (мой) | [`3sWAgX3w…`](https://explorer.solana.com/address/3sWAgX3wWiki2evYVGvSSD7coye9yJsbZPhHs5ujZeA2?cluster=devnet) |
| `open_treasury` | [tx](https://explorer.solana.com/tx/5jHRPvP9toDJWVjWz1cimoSrdj5MKJ2ovHvVrvgj2GApYzX78Jod9CcMmcKAcTCP2VPNNkNY7Uc6tCDmZFnqdhEq?cluster=devnet) |
| `register_member` | [tx](https://explorer.solana.com/tx/37JMMpV7aab4a8USZWc8Qcn8HBEfxtmvsdHSfxBeqXjw1WeU6GxNu6p72Hafm3d5bwSymdMgnFbWw374sYwcrXT?cluster=devnet) |
| `deposit(100)` | [tx](https://explorer.solana.com/tx/B36DHr65vKsnezep91XbZfuUKhjP838cmXpuxH8deufw53FfJivLanjAJNNHMgKvCPBBYeC6CbR783EYTpURhxa?cluster=devnet) |
| `withdraw(40)` | [tx](https://explorer.solana.com/tx/3eGqQsGxpq3cwWAr4H12aQwuxKEdEXKenbhGPmgKscGifHjqE7W4tedy2PCLCeTvL5cdHYpTwPRB9V1DrRfzYnYE?cluster=devnet) |

Сценарий: внесено 100 → возвращено 40 LP → получено 40 токенов. Осталось `assets = 60`, `lp_supply = 60`.

## CPI в транзакции вывода
В Explorer у [транзакции withdraw](https://explorer.solana.com/tx/3eGqQsGxpq3cwWAr4H12aQwuxKEdEXKenbhGPmgKscGifHjqE7W4tedy2PCLCeTvL5cdHYpTwPRB9V1DrRfzYnYE?cluster=devnet) внутри нашей инструкции два вызова Token Program:

1. **Burn** — сжигаем LP с аккаунта участника. Право даёт подпись участника, она передаётся в CPI как есть.
2. **TransferChecked** — токены из `reserve_a` уходят участнику. Владелец резерва — PDA `Treasury`, его «подпись» программа получает через `invoke_signed` (seeds `["treasury", mint, bump]`).

Ключа от PDA нет ни у кого, поэтому второй перевод возможен только изнутри программы и только по её правилам.

Ошибки: `ZeroAmount`, `NoLiquidity` (в казне нет LP), `WithdrawTooSmall` (вышло бы 0 токенов); больше LP, чем есть, — отказ `burn` в Token Program.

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
13 passing: недели 8–9 + частичный вывод, полный вывод, вывод сверх баланса, вывод 0, вывод без записи.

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
