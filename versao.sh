#!/bin/sh
# Troca a versão publicada no site: ./versao.sh 0.1.4
# Lê o SHA256SUMS.txt da release e atualiza versão, links e SHA-256 no index.html e no llms.txt.
# Rode depois que a release estiver no ar. Nada é alterado se faltar algum arquivo nela.
set -eu
cd "$(dirname "$0")"
nova=${1:?uso: ./versao.sh <versão>, por exemplo ./versao.sh 0.1.4}
echo "$nova" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$' || { echo "versão inválida: $nova" >&2; exit 2; }
atual=$(sed -n 's/.*"versao": "\(.*\)".*/\1/p' index.html)
repo=https://github.com/codigocentral/code-terminal/releases/download
somas=$(curl -fsSL "${SOMAS:-$repo/v$nova/SHA256SUMS.txt}")

troca="s/\\Q$atual\\E/$nova/g;"
bloco=$(sed -n '/id="versao"/,/<\/script>/p' index.html)
for velho in $(echo "$bloco" | sed -n 's/.*"arquivo": "\(.*\)".*/\1/p'); do
  arquivo=$(echo "$velho" | sed "s/$atual/$nova/")
  antes=$(echo "$bloco" | grep -A1 "\"$velho\"" | sed -n 's/.*"sha256": "\(.*\)".*/\1/p')
  depois=$(echo "$somas" | awk -v a="$arquivo" '$2 == a { print $1 }')
  [ -n "$antes" ] && [ -n "$depois" ] || { echo "sem SHA-256 de $arquivo na release $nova" >&2; exit 1; }
  troca="$troca s/$antes/$depois/g;"
done
perl -pi -e "$troca" index.html llms.txt
echo "site na versão $nova"
