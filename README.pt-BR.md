# protobench-parts

[In English](README.md)

As peças que vêm com o [Protobench](https://protobench.3dneweraai.com), uma
bancada onde um projeto de Arduino é montado, roda e é medido em simulação. Cada
uma é uma pasta em [`parts`](parts/), e o Protobench carrega todas de um arquivo
só, [`protobench.library`](protobench.library).

É uma biblioteca como outra qualquer: quem quer as próprias peças faz um
repositório como este. O Protobench ainda não abre uma pelo nome do repositório:
isso está sendo feito.

## Uma peça

| Arquivo | O que diz |
| --- | --- |
| `part.json` | As pernas, o que há entre elas, quanto aguenta, como uma mão ajusta, o que a verificação e o guia de montagem precisam saber, e o que o código dela ouve |
| `drawing.json` | Como ela aparece na bancada, e o que gira, brilha ou é apertado |
| `symbol.json` | Como é desenhada num esquema, e o que ela é no KiCad |
| `guide.json` | Tudo o que se conta dela, em inglês e em português |
| `practice.ino` | O sketch que a mostra funcionando |
| `code/` | O que ela faz no tempo, em Rust, para a que tem memória ou relógio. A maioria não tem. |
| `tests/` | Circuitos com a peça, cada um com um sketch de verdade e os [cenários](https://github.com/3dneweraai/protobench/blob/main/docs/scenarios.md) que dizem o que tem que acontecer |

[Peças como pacotes](https://github.com/3dneweraai/protobench/blob/main/docs/part-packages.pt-BR.md)
diz por que é assim, e
[o código de uma peça](https://github.com/3dneweraai/protobench/blob/main/docs/part-code.pt-BR.md)
o que o código e a bancada dizem um ao outro. Em Rust, o [`sdk`](sdk/) diz isso
por você.

## Mudar uma

```bash
./pack.sh
```

compila o código das peças, confere cada pasta e escreve o `protobench.library`.
Precisa do Rust com o alvo `wasm32-unknown-unknown`, e pega o empacotador do
Protobench. O que foi empacotado vai no mesmo commit: a CI recusa um arquivo que
não seja o que as pastas empacotam.

Os testes rodam nos próprios módulos, pela bancada do Protobench:

```bash
cargo test
```

Cada circuito no `tests` de uma peça são quatro arquivos de mesmo nome: o
projeto, `.json`, o sketch, `.ino`, o programa feito dele, `.hex`, e os cenários,
`.yaml`. O `./sketches.sh` compila os sketches que mudaram, e precisa do
`arduino-cli`.

O código de uma peça não consegue abrir um arquivo, alcançar a rede nem rodar sem
fim: não existe chamada para isso. Veja
[confiança](https://github.com/3dneweraai/protobench/blob/main/docs/part-packages.pt-BR.md#confiança).

## Uma versão

Uma tag, `v1.2.0`, é uma versão. O Protobench guarda uma cópia de uma delas, pelo
hash, e uma nova chega lá por um pull request que troca essa cópia, com todos os
testes da bancada rodando sobre ela.

## Licença

[MIT](LICENSE-MIT) ou [Apache 2.0](LICENSE-APACHE), como preferir.
