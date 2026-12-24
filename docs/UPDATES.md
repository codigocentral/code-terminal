# Aviso de versão nova

Ao abrir e a cada 6 horas, o Code Terminal consulta a release pública mais
recente no GitHub. Havendo versão mais nova, uma faixa discreta aparece no canto
inferior direito da janela.

- **Clique na faixa:** abre o diálogo. Enter abre a página da release no
  navegador do sistema; Esc deixa para depois.
- **"×" na faixa ou Esc no diálogo:** não avisa mais daquela versão. A próxima
  volta a avisar.
- **Paleta → "Verificar atualizações":** consulta na hora e mostra o resultado,
  inclusive quando não há versão nova ou a rede falhou.

A faixa nunca captura o teclado: Enter e Esc continuam indo para o terminal até
o diálogo ser aberto.

## Desligar

Em **Configurações → Sobre → Verificar atualizações automaticamente**, ou no
arquivo de configuração:

```toml
[updates]
check_automatically = false
```

A escolha é lida antes de cada checagem e vale sem reiniciar.

## O que é enviado

Um GET para `api.github.com`, com a versão do Code Terminal no `User-Agent`.
Nenhum outro dado do usuário ou da máquina. Sem rede ou com erro, a checagem
automática fica em silêncio.

## O que ainda não faz

O app não baixa nem instala a versão nova: isso continua manual, pela página da
release (ver [INSTALLERS.md](INSTALLERS.md)).
