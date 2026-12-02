# Code Terminal

<img src="assets/brand/code-terminal.png" width="96" height="96" alt="Logo do Code Terminal">

Emulador de terminal de código aberto para macOS, Windows e Linux. Use seu shell em abas verticais e painéis divididos, retome sessões de trabalho e acompanhe agentes de código na barra lateral.

Criado por Diogo Costa Santos e publicado pela Código Central sob a licença GPL-3.0-or-later.

![Code Terminal no tema escuro com duas abas e painéis de testes e Git](assets/screenshots/code-terminal-dark.png)

## Instalação

O Code Terminal está em pré-lançamento. Os instaladores estão na [página de releases](https://github.com/codigocentral/code-terminal/releases): Windows e Linux na versão `0.1.2`; o macOS segue na `0.1.1`.

| Plataforma | Como instalar |
| --- | --- |
| macOS (Apple Silicon) | Baixe o DMG notarizado da [versão 0.1.1](https://github.com/codigocentral/code-terminal/releases/tag/v0.1.1), abra a imagem e arraste **Code Terminal** para **Aplicativos**. A edição da Mac App Store aguarda suporte ao shell interativo completo na sandbox. |
| Windows x64 | Baixe e execute o `setup.exe` da [versão 0.1.2](https://github.com/codigocentral/code-terminal/releases/tag/v0.1.2), ainda sem assinatura Authenticode. A publicação na Microsoft Store está pendente. |
| Linux x64 | Baixe o `.deb` da [versão 0.1.2](https://github.com/codigocentral/code-terminal/releases/tag/v0.1.2), validado no Debian 12 e no Ubuntu 24.04, e instale com `sudo apt install ./code-terminal_0.1.2_amd64.deb`. |

Veja as instruções para gerar os pacotes e os requisitos por plataforma no [guia de instaladores](docs/INSTALLERS.md) e no [guia de build](DEPLOYMENT.md).

### Rodar a partir do código

Instale o Rust estável e as dependências da sua plataforma. Rode o comando na raiz do repositório.

```bash
cargo run --locked --bin code-terminal
```

O app abre em tema escuro em um perfil novo. Para trocar o tema, abra **Configurações → Aparência**. O [arquivo de exemplo](config/config.example.toml) documenta temas, atalhos e opções do shell. Para usar um perfil separado, defina `CODE_TERMINAL_CONFIG_DIR` para a pasta que contém o `config.toml`.

## Recursos

- **Interface de terminal** com aceleração por GPU, temas, abas verticais agrupáveis, painéis divididos, busca no histórico e imagens inline.
- **Sessões persistentes** que podem manter o shell em execução quando você fecha a janela. [Abas persistentes](docs/PERSISTENT_TABS.md)
- **Agentes de código** com avisos por painel e hooks para acompanhar o trabalho na barra lateral. [Integração com agentes](docs/AGENT_INTEGRATION.md)
- **Conexões SSH** a partir dos hosts de `~/.ssh/config` e navegador em janela própria. [Gerenciador SSH](docs/SSH_MANAGER.md) · [Navegador](docs/BROWSER.md)
- **Automação e extensões** com CLI, Socket API e plugins WASM. [Socket API](docs/SOCKET_API.md) · [Plugin API](docs/PLUGIN_API.md)

## Desenvolvimento

O terminal usa Rust, wgpu, winit, glyphon, portable-pty e vte. A [arquitetura](docs/ARCHITECTURE.md) descreve o fluxo entre o shell, o emulador e a interface. As [medições de desempenho](docs/BENCHMARKS.md) acompanham consumo de memória e latência.

```bash
cargo check --locked
cargo test --locked --all-features --all-targets
```

Para contribuir, faça um fork, crie uma branch para a mudança e abra um pull request. Na primeira contribuição, indique a concordância com o [CLA](CLA.md).

[Changelog](docs/CHANGELOG.md) · [Guia de build](DEPLOYMENT.md) · [Arquitetura](docs/ARCHITECTURE.md)

## Licença e contato

O Code Terminal é licenciado sob a [GNU GPL, versão 3 ou posterior](LICENSE). A [exceção para plugins](LICENSE-PLUGIN-EXCEPTION.md) permite que plugins WASM que usam apenas a API pública tenham sua própria licença.

Para falar sobre suporte ou integração com o Code Terminal, [entre em contato com a Código Central](https://codigocentral.com.br/contato).
