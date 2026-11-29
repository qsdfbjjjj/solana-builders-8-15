/**
 * Program IDL in camelCase format in order to be used in JS/TS.
 *
 * Note that this is only a type helper and is not the actual IDL. The original
 * IDL can be found at `target/idl/lp_vault.json`.
 */
export type LpVault = {
  "address": "HKYpREVAF7cpu4N2n1bvrkGNu5KEYFp8KwPbCbveNucR",
  "metadata": {
    "name": "lpVault",
    "version": "0.1.0",
    "spec": "0.1.0",
    "description": "Liquidity Vault: учебный DeFi-treasury на Solana (Anchor)"
  },
  "instructions": [
    {
      "name": "closePosition",
      "docs": [
        "Вывести всю ликвидность и закрыть позицию."
      ],
      "discriminator": [
        123,
        134,
        81,
        0,
        49,
        68,
        98,
        98
      ],
      "accounts": [
        {
          "name": "admin",
          "docs": [
            "mut: при close_position админу возвращается рента"
          ],
          "writable": true,
          "signer": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "treasury",
          "writable": true
        },
        {
          "name": "tokenMint",
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "tokenMintB",
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "reserveA",
          "writable": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "reserveB",
          "writable": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "positionNftMint",
          "writable": true
        },
        {
          "name": "positionNftAccount",
          "writable": true
        },
        {
          "name": "personalPosition",
          "writable": true
        },
        {
          "name": "poolState",
          "writable": true
        },
        {
          "name": "tickArrayLower",
          "writable": true
        },
        {
          "name": "tickArrayUpper",
          "writable": true
        },
        {
          "name": "poolVaultA",
          "writable": true
        },
        {
          "name": "poolVaultB",
          "writable": true
        },
        {
          "name": "clmmProgram",
          "address": "DRayAUgENGQBKVaX8owNhgzkEDyoHTGVEGHVJT1E9pfH"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        },
        {
          "name": "tokenProgram"
        },
        {
          "name": "tokenProgram2022",
          "address": "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"
        },
        {
          "name": "memoProgram",
          "address": "MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr"
        }
      ],
      "args": [
        {
          "name": "amountAMin",
          "type": "u64"
        },
        {
          "name": "amountBMin",
          "type": "u64"
        }
      ]
    },
    {
      "name": "collectFees",
      "docs": [
        "Забрать накопленные комиссии позиции в treasury."
      ],
      "discriminator": [
        164,
        152,
        207,
        99,
        30,
        186,
        19,
        182
      ],
      "accounts": [
        {
          "name": "admin",
          "docs": [
            "mut: при close_position админу возвращается рента"
          ],
          "writable": true,
          "signer": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "treasury",
          "writable": true
        },
        {
          "name": "tokenMint",
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "tokenMintB",
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "reserveA",
          "writable": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "reserveB",
          "writable": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "positionNftMint",
          "writable": true
        },
        {
          "name": "positionNftAccount",
          "writable": true
        },
        {
          "name": "personalPosition",
          "writable": true
        },
        {
          "name": "poolState",
          "writable": true
        },
        {
          "name": "tickArrayLower",
          "writable": true
        },
        {
          "name": "tickArrayUpper",
          "writable": true
        },
        {
          "name": "poolVaultA",
          "writable": true
        },
        {
          "name": "poolVaultB",
          "writable": true
        },
        {
          "name": "clmmProgram",
          "address": "DRayAUgENGQBKVaX8owNhgzkEDyoHTGVEGHVJT1E9pfH"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        },
        {
          "name": "tokenProgram"
        },
        {
          "name": "tokenProgram2022",
          "address": "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"
        },
        {
          "name": "memoProgram",
          "address": "MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr"
        }
      ],
      "args": []
    },
    {
      "name": "deposit",
      "docs": [
        "Пользователь вносит токены и получает LP-токены — свою долю в treasury."
      ],
      "discriminator": [
        242,
        35,
        198,
        137,
        82,
        225,
        242,
        182
      ],
      "accounts": [
        {
          "name": "user",
          "writable": true,
          "signer": true
        },
        {
          "name": "treasury",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  116,
                  114,
                  101,
                  97,
                  115,
                  117,
                  114,
                  121
                ]
              },
              {
                "kind": "account",
                "path": "tokenMint"
              }
            ]
          }
        },
        {
          "name": "member",
          "docs": [
            "Без карточки депозит невозможен: аккаунт по этим seeds должен существовать."
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  109,
                  101,
                  109,
                  98,
                  101,
                  114
                ]
              },
              {
                "kind": "account",
                "path": "treasury"
              },
              {
                "kind": "account",
                "path": "user"
              }
            ]
          }
        },
        {
          "name": "tokenMint",
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "lpMint",
          "writable": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "reserveA",
          "writable": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "userTokenAccount",
          "writable": true
        },
        {
          "name": "userLpAccount",
          "writable": true
        },
        {
          "name": "tokenProgram"
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "openPosition",
      "docs": [
        "Неделя 13: открыть позицию Raydium CLMM в диапазоне [tick_lower, tick_upper]."
      ],
      "discriminator": [
        135,
        128,
        47,
        77,
        15,
        152,
        240,
        49
      ],
      "accounts": [
        {
          "name": "admin",
          "docs": [
            "Админ платит ренту за NFT и служебные аккаунты Raydium."
          ],
          "writable": true,
          "signer": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "treasury",
          "writable": true
        },
        {
          "name": "tokenMint",
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "tokenMintB",
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "reserveA",
          "writable": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "reserveB",
          "writable": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "positionNftMint",
          "docs": [
            "Новый NFT позиции (новый keypair, подписывает)."
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "positionNftAccount",
          "writable": true
        },
        {
          "name": "personalPosition",
          "writable": true
        },
        {
          "name": "poolState",
          "writable": true
        },
        {
          "name": "tickArrayLower",
          "writable": true
        },
        {
          "name": "tickArrayUpper",
          "writable": true
        },
        {
          "name": "poolVaultA",
          "writable": true
        },
        {
          "name": "poolVaultB",
          "writable": true
        },
        {
          "name": "clmmProgram",
          "address": "DRayAUgENGQBKVaX8owNhgzkEDyoHTGVEGHVJT1E9pfH"
        },
        {
          "name": "rent",
          "address": "SysvarRent111111111111111111111111111111111"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        },
        {
          "name": "tokenProgram"
        },
        {
          "name": "associatedTokenProgram",
          "address": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
        },
        {
          "name": "tokenProgram2022",
          "address": "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"
        }
      ],
      "args": [
        {
          "name": "tickLower",
          "type": "i32"
        },
        {
          "name": "tickUpper",
          "type": "i32"
        },
        {
          "name": "tickArrayLowerStart",
          "type": "i32"
        },
        {
          "name": "tickArrayUpperStart",
          "type": "i32"
        },
        {
          "name": "amountAMax",
          "type": "u64"
        },
        {
          "name": "amountBMax",
          "type": "u64"
        },
        {
          "name": "baseA",
          "type": "bool"
        }
      ]
    },
    {
      "name": "openTreasury",
      "docs": [
        "Один раз создаёт настройки treasury, LP-токен и хранилище токенов."
      ],
      "discriminator": [
        161,
        95,
        37,
        240,
        19,
        158,
        64,
        184
      ],
      "accounts": [
        {
          "name": "admin",
          "writable": true,
          "signer": true
        },
        {
          "name": "tokenMint"
        },
        {
          "name": "treasury",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  116,
                  114,
                  101,
                  97,
                  115,
                  117,
                  114,
                  121
                ]
              },
              {
                "kind": "account",
                "path": "tokenMint"
              }
            ]
          }
        },
        {
          "name": "reserveA",
          "docs": [
            "Хранилище: токен-аккаунт, которым владеет PDA treasury."
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  101,
                  115,
                  101,
                  114,
                  118,
                  101,
                  95,
                  97
                ]
              },
              {
                "kind": "account",
                "path": "tokenMint"
              }
            ]
          }
        },
        {
          "name": "lpMint",
          "docs": [
            "LP-токен: выпускать его может только PDA treasury."
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  108,
                  112,
                  95,
                  109,
                  105,
                  110,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "tokenMint"
              }
            ]
          }
        },
        {
          "name": "tokenProgram"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "registerMember",
      "docs": [
        "Пользователь создаёт свою карточку («открывает позицию»)."
      ],
      "discriminator": [
        44,
        19,
        160,
        59,
        17,
        122,
        38,
        16
      ],
      "accounts": [
        {
          "name": "user",
          "writable": true,
          "signer": true
        },
        {
          "name": "treasury"
        },
        {
          "name": "member",
          "docs": [
            "Адрес карточки вычисляется из treasury и пользователя, поэтому у одного",
            "пользователя в одном treasury она может быть только одна."
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  109,
                  101,
                  109,
                  98,
                  101,
                  114
                ]
              },
              {
                "kind": "account",
                "path": "treasury"
              },
              {
                "kind": "account",
                "path": "user"
              }
            ]
          }
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "resync",
      "docs": [
        "Вернуть treasury в обычный режим, когда всё снова в TOKEN_A."
      ],
      "discriminator": [
        162,
        92,
        69,
        92,
        8,
        51,
        143,
        101
      ],
      "accounts": [
        {
          "name": "admin",
          "signer": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "treasury",
          "writable": true
        },
        {
          "name": "reserveA",
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "reserveB",
          "relations": [
            "treasury"
          ]
        }
      ],
      "args": []
    },
    {
      "name": "setPairToken",
      "docs": [
        "Админ один раз задаёт второй токен пары и создаёт для него хранилище treasury."
      ],
      "discriminator": [
        163,
        52,
        5,
        185,
        63,
        95,
        161,
        132
      ],
      "accounts": [
        {
          "name": "admin",
          "writable": true,
          "signer": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "treasury",
          "writable": true
        },
        {
          "name": "tokenMintB"
        },
        {
          "name": "reserveB",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  101,
                  115,
                  101,
                  114,
                  118,
                  101,
                  95,
                  98
                ]
              },
              {
                "kind": "account",
                "path": "treasury.tokenMint",
                "account": "treasury"
              }
            ]
          }
        },
        {
          "name": "tokenProgram"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "swap",
      "docs": [
        "Неделя 12: treasury меняет токены через пул Raydium CLMM (amount_in = u64::MAX — весь баланс)."
      ],
      "discriminator": [
        248,
        198,
        158,
        145,
        225,
        117,
        135,
        200
      ],
      "accounts": [
        {
          "name": "admin",
          "signer": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "treasury",
          "writable": true
        },
        {
          "name": "tokenMint",
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "tokenMintB",
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "reserveA",
          "writable": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "reserveB",
          "writable": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "poolState",
          "writable": true
        },
        {
          "name": "ammConfig"
        },
        {
          "name": "observationState",
          "writable": true
        },
        {
          "name": "poolVaultA",
          "writable": true
        },
        {
          "name": "poolVaultB",
          "writable": true
        },
        {
          "name": "clmmProgram",
          "address": "DRayAUgENGQBKVaX8owNhgzkEDyoHTGVEGHVJT1E9pfH"
        },
        {
          "name": "tokenProgram"
        },
        {
          "name": "tokenProgram2022",
          "address": "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"
        },
        {
          "name": "memoProgram",
          "address": "MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr"
        }
      ],
      "args": [
        {
          "name": "amountIn",
          "type": "u64"
        },
        {
          "name": "minAmountOut",
          "type": "u64"
        },
        {
          "name": "aToB",
          "type": "bool"
        }
      ]
    },
    {
      "name": "withdraw",
      "docs": [
        "Пользователь возвращает LP-токены и забирает свою долю токенов."
      ],
      "discriminator": [
        183,
        18,
        70,
        156,
        148,
        109,
        161,
        34
      ],
      "accounts": [
        {
          "name": "user",
          "writable": true,
          "signer": true
        },
        {
          "name": "treasury",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  116,
                  114,
                  101,
                  97,
                  115,
                  117,
                  114,
                  121
                ]
              },
              {
                "kind": "account",
                "path": "tokenMint"
              }
            ]
          }
        },
        {
          "name": "member",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  109,
                  101,
                  109,
                  98,
                  101,
                  114
                ]
              },
              {
                "kind": "account",
                "path": "treasury"
              },
              {
                "kind": "account",
                "path": "user"
              }
            ]
          }
        },
        {
          "name": "tokenMint",
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "lpMint",
          "writable": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "reserveA",
          "writable": true,
          "relations": [
            "treasury"
          ]
        },
        {
          "name": "userTokenAccount",
          "writable": true
        },
        {
          "name": "userLpAccount",
          "writable": true
        },
        {
          "name": "tokenProgram"
        }
      ],
      "args": [
        {
          "name": "lp",
          "type": "u64"
        }
      ]
    }
  ],
  "accounts": [
    {
      "name": "member",
      "discriminator": [
        54,
        19,
        162,
        21,
        29,
        166,
        17,
        198
      ]
    },
    {
      "name": "treasury",
      "discriminator": [
        238,
        239,
        123,
        238,
        89,
        1,
        168,
        253
      ]
    }
  ],
  "errors": [
    {
      "code": 6000,
      "name": "zeroAmount",
      "msg": "Сумма должна быть больше нуля"
    },
    {
      "code": 6001,
      "name": "lpTooSmall",
      "msg": "Депозит слишком мал: LP-токенов вышло бы 0"
    },
    {
      "code": 6002,
      "name": "noLiquidity",
      "msg": "В treasury нет lp"
    },
    {
      "code": 6003,
      "name": "withdrawTooSmall",
      "msg": "Вывод слишком мал: токенов вышло бы 0"
    },
    {
      "code": 6004,
      "name": "mathOverflow",
      "msg": "Переполнение при расчёте"
    },
    {
      "code": 6005,
      "name": "unauthorized",
      "msg": "Только администратор treasury"
    },
    {
      "code": 6006,
      "name": "pairAlreadySet",
      "msg": "Пара токенов уже задана"
    },
    {
      "code": 6007,
      "name": "pairNotSet",
      "msg": "Пара токенов ещё не задана"
    },
    {
      "code": 6008,
      "name": "wrongPool",
      "msg": "Пул не той пары или не той программы"
    },
    {
      "code": 6009,
      "name": "deployed",
      "msg": "Средства treasury в рынке: депозит и вывод на паузе"
    },
    {
      "code": 6010,
      "name": "tokenBNotZero",
      "msg": "На treasury ещё есть TOKEN_B"
    },
    {
      "code": 6011,
      "name": "positionAlreadyOpen",
      "msg": "Позиция уже открыта"
    },
    {
      "code": 6012,
      "name": "positionOpen",
      "msg": "Позиция открыта — сначала закройте её"
    },
    {
      "code": 6013,
      "name": "noOpenPosition",
      "msg": "Нет открытой позиции (или это чужая позиция)"
    }
  ],
  "types": [
    {
      "name": "member",
      "docs": [
        "Карточка пользователя. PDA: [\"member\", treasury, owner]."
      ],
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "treasury",
            "type": "pubkey"
          },
          {
            "name": "owner",
            "type": "pubkey"
          },
          {
            "name": "contributed",
            "docs": [
              "Сколько токенов пользователь внёс и ещё не забрал."
            ],
            "type": "u64"
          },
          {
            "name": "lp",
            "docs": [
              "Сколько LP-токенов он получил и ещё не вернул."
            ],
            "type": "u64"
          },
          {
            "name": "bump",
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "treasury",
      "docs": [
        "Настройки treasury. PDA: [\"treasury\", token_mint]."
      ],
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "admin",
            "docs": [
              "Администратор (платит за создание, позже управляет средствами)."
            ],
            "type": "pubkey"
          },
          {
            "name": "tokenMint",
            "docs": [
              "Токен, который принимает treasury."
            ],
            "type": "pubkey"
          },
          {
            "name": "reserveA",
            "docs": [
              "Хранилище токенов (его владелец — PDA treasury)."
            ],
            "type": "pubkey"
          },
          {
            "name": "lpMint",
            "docs": [
              "LP-токен (mint authority — PDA treasury)."
            ],
            "type": "pubkey"
          },
          {
            "name": "assets",
            "docs": [
              "Сколько токенов treasury считает своими."
            ],
            "type": "u64"
          },
          {
            "name": "lpSupply",
            "docs": [
              "Сколько LP-токенов выпущено."
            ],
            "type": "u64"
          },
          {
            "name": "bump",
            "type": "u8"
          },
          {
            "name": "tokenMintB",
            "docs": [
              "Неделя 12: второй токен пары (TOKEN_B пула) и его хранилище."
            ],
            "type": "pubkey"
          },
          {
            "name": "reserveB",
            "type": "pubkey"
          },
          {
            "name": "deployed",
            "docs": [
              "Деньги «в рынке» (был swap или открыта позиция): депозит и вывод на паузе."
            ],
            "type": "bool"
          },
          {
            "name": "positionNft",
            "docs": [
              "Неделя 13: NFT открытой позиции Raydium (Pubkey::default() — позиции нет)."
            ],
            "type": "pubkey"
          },
          {
            "name": "positionPool",
            "type": "pubkey"
          }
        ]
      }
    }
  ]
};
