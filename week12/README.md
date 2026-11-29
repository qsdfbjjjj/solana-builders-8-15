# Week 12 — Swap через Raydium с защитой от slippage

**LP Vault** — учебный пул ликвидности на Solana (Anchor 1.1). Пользователи сдают токен в общую казну (`Treasury`) и получают LP-токены — квитанцию на свою долю. Позже казна сама торгует и размещает ликвидность в Raydium CLMM.

## Задание недели
Казна меняет свои токены в пуле Raydium CLMM через CPI и не принимает обмен хуже заданного минимума.

## Devnet (`scripts/raydium-devnet.ts`, `WEEK=12`)
| | |
|---|---|
| Программа | [`HKYpREVA…`](https://explorer.solana.com/address/HKYpREVAF7cpu4N2n1bvrkGNu5KEYFp8KwPbCbveNucR?cluster=devnet) |
| Пул (неделя 11) | [`FuuV9v6R…`](https://explorer.solana.com/address/FuuV9v6RtCNKX2TpcSPAABxBb322RaxNkp6xrun17F2q?cluster=devnet) |
| Treasury на TOKEN_A | [`DQ1qPXxE…`](https://explorer.solana.com/address/DQ1qPXxEaupg1KL7kmnZWd2vyMt4hddvCS4AkPFeDJci?cluster=devnet) |
| `set_pair_token` | [tx](https://explorer.solana.com/tx/4WU4Y2fBgriY6tsTd7jMKWgm7VMrvwceUteA5GbfPBfYFqDMYh26egEyGetyVHraTgQKwqF9UqDVHoYDJBomgz7P?cluster=devnet) |
| `deposit` 1 000 A ×2 | [tx](https://explorer.solana.com/tx/3otNB9WiEptg8PJxghQbvCKuRGXowu5sNjgj2s9N2euM1MUHsXa3xhNxbM7h6zuENXb14kvM674ofJJf9QbJies9?cluster=devnet) · [tx](https://explorer.solana.com/tx/489Ai6PTN65ZA41AGbtjzKhfPs7GHYok9hghwrqsLW2vN1vGbmKYvgRWVmEDAGcrRrN3u1Fokxgdz5SeCQJNjCtg?cluster=devnet) |
| swap 300 A→B с `min_amount_out` +5 % — **отклонён** | [tx](https://explorer.solana.com/tx/43zvatbYLAU2uCt9ghuxc2TPtKtwp8HjXHmSr3ckg1LhZVoh2caP1LmMHhq4FBmJBSoDd5BtYz3zpgWFjcghvDZk?cluster=devnet) |
| swap 300 A→B с `min_amount_out` −1 % — прошёл | [tx](https://explorer.solana.com/tx/2YxGWokVZ9EZvkchqq4NrGfGkUnTobTZ4SurT7oxbC78DWhaKKZHBBoDKAkCSsywPvTB2jjpLQdUVoz8jF4u9JHi?cluster=devnet) |
| swap всего B→A (`u64::MAX`) + `resync` | [tx](https://explorer.solana.com/tx/4TqYhnBjG6NYaL4DvXbkwJu4i1qBg4DXyLFjD3sUoKEpZWV23xrWmz2ShQ5Aw2P4WXprvg251eBkaBsJD1JhQjQk?cluster=devnet) |
| `withdraw` всех LP | [tx](https://explorer.solana.com/tx/4G8Vq3bCxufgW63rVJ4vr4JRiHkixBh15ZdjMLbJmSMNixMtwxk36i5c5G8QpsXyw7jcHUkmpi5uvCARpyn18yBq?cluster=devnet) |

## Что получилось
| | |
|---|---|
| Цена до обмена | 1.0000 |
| Ожидаемый выход за 300 A (SDK) | 299.1878 B |
| Обмен с минимумом 314.15 B | откат, `TooLittleOutputReceived` |
| Обмен с минимумом 296.20 B | получено 299.1878 B |
| Цена после | 0.99958 |
| Казна после обмена | A = 1 700, B = 299.19 |
| `assets` после обратного обмена и `resync` | 1 998.50 (внесено 2 000) |

Минус 1.5 A — две комиссии пула по 0.25 % и небольшое проскальзывание. Убыток лёг на всех держателей LP пропорционально: LP не сжигались и не допечатывались, изменились только `assets`.

## Как устроено
- `set_pair_token` — админ один раз указывает второй токен пары. Программа заводит `reserve_b` (PDA `["reserve_b", mint]`, владелец — PDA `Treasury`).
- `swap(amount_in, min_amount_out, a_to_b)` — **CPI в Raydium `swap_v2`**. Токены принадлежат PDA, поэтому подписывает тоже PDA (`invoke_signed`); админ только вызывает инструкцию.
- Инструкция Raydium собирается вручную в `src/raydium.rs`: дискриминатор `sha256("global:swap_v2")[..8]`, аргументы в Borsh, аккаунты в порядке Raydium — без внешнего крейта.
- **Slippage.** Скрипт заранее считает ожидаемый выход через Raydium SDK (`PoolUtils.computeAmountOutFormat`) и ставит `min_amount_out` на 1 % ниже. Отдаст пул меньше — Raydium откатит транзакцию целиком.
- **Проверка пула** (`WrongPool`): владелец аккаунта пула — программа Raydium CLMM, mint-ы и хранилища пула совпадают с A/B казны.
- `amount_in = u64::MAX` — обменять весь текущий баланс, без остатков-«пыли».
- После обмена `deployed = true`: `deposit` и `withdraw` отвечают `Deployed`, пока деньги не в TOKEN_A. `resync` пересчитывает `assets` по фактическому балансу и снимает паузу — прибыль или убыток автоматически распределяется по всем LP.
- Всё, что касается пула, — только админ (`Unauthorized`).

## Как повторить
```bash
npm install
anchor build && anchor deploy --provider.cluster devnet
ANCHOR_PROVIDER_URL=https://api.devnet.solana.com ANCHOR_WALLET=<keypair> WEEK=12 npx tsx scripts/raydium-devnet.ts
npm test        # недели 8–10 на локальном валидаторе
```
Нужен `devnet-pool.json` из недели 11.
