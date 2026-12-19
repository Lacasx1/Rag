# Mpro v2.0 - com suporte xHTTP (SplitHTTP)

Proxy multi-protocolo em Rust com suporte exclusivo para o protocolo xHTTP (SplitHTTP) na porta 443, compatível com o cliente **XHTTP-DEMO**.

## O que mudou na v2.0

| Recurso | v1.0 | v2.0 |
|---------|------|------|
| xHTTP/SplitHTTP exclusivo | Não | Sim (opção 04) |
| TLS termination | Passthrough | Terminação com rustls |
| Porta 443 automática | Manual | Automática (opção 04) |
| Certificados auto-assinados | Não | Gerados automaticamente |
| UDP + QUIC na 443 | Manual | Auto-ativados |
| SocksRevive compatibilidade | Não | Sim |

## Instalação

```bash
# Clonar ou copiar os arquivos para o servidor
git clone https://github.com/Lacasx1/Rag.git
cd Rag

# Compilar e instalar
chmod +x install.sh
./install.sh
```

O instalador também compila `xhttp-go`, baseado no servidor XHTTP do BTUN v1.0.44, e instala o resultado em `/opt/mpro/proxy-xhttp`. Esse servidor usa TLS com ALPN HTTP/2 (`h2`) e HTTP/1.1, sessões GET/POST persistentes, retomada por SID e ACKs de download. A dependência `golang-go` é instalada automaticamente quando necessário; o código é compatível com Go 1.13 ou superior. O BHTTP mantém suas sessões persistentes e aplica keepalive TCP e `TCP_USER_TIMEOUT` para reduzir quedas silenciosas em redes móveis.

## Uso

```bash
rag   # Abre o menu
```

### Opção 01 — Configurar portas

**[01] CONFIGURAR PORTAS** abre um submenu com **[01] ABRIR PORTA**, **[02] HCR ABRIR PORTA** e **[03] HCR INSTALAR / ATUALIZAR SERVIDOR**. A opção normal mantém o fluxo HTTP legado compatível com a opção 1 do AWProxy e pergunta se HTTPS/TLS deve ser ativado. A opção HCR usa o pacote Linux amd64 versionado em `assets/hcr-server-linux-amd64.tar.gz` neste repositório (`Lacasx1/Rag`); o menu confere o SHA-256 fixado no código antes de instalar e mantém backup do binário anterior. Também é possível instalar manualmente em `/opt/mpro/hcr-server`, `/opt/hcr-server/hcr-server`, `/usr/local/bin/hcr-server` ou `/usr/bin/hcr-server`. Antes de verificar ou instalar o binário, o menu solicita a porta TCP do HCR (Enter mantém a porta configurada, inicialmente 8880), valida conflitos e salva a escolha em `/opt/mpro/hcr.port`. Em seguida ele cria e inicia a unit `hcr-<porta>.service` com transporte `plain` (sem TLS) e destino SSH `127.0.0.1:22`, detecta o formato de argumentos aceito pelo binário (`-listen/-target/-transport` ou `--port/--transport`) e tenta o formato alternativo se a porta não subir, confirma que a porta escolhida está escutando e faz rollback da unit se o serviço falhar. Uma unit existente para a porta escolhida nunca é sobrescrita: o menu só pergunta se deve iniciá-la. O handler HCR TLS legado do modo multiprotocolo não substitui este serviço HCR plain.

Na opção 1, o handler segue o fluxo do WZPRO: envia `HTTP/1.1 101 Switching Protocols`, lê até 1024 bytes, envia `HTTP/1.1 200 <status>` e então seleciona o backend. Quando o HCR está ativado naquela porta, o `101` é enviado antes de aguardar o primeiro frame HCR; frames HCR reconhecidos são encaminhados ao servidor HCR na porta configurada em `/opt/mpro/hcr.port`, e os demais seguem o fluxo normal da opção 1. Não envia o segundo `101` nem retransmite aquele buffer inicial ao backend. A sequência `101`, `101`, `200` com o mesmo texto e o encaminhamento do preâmbulo continuam reservados ao multiprotocolo quando ele está ativo para a porta. O texto `<status>` vem da configuração do serviço, por exemplo `Aznet`. Se “somente SSH” estiver ativa, encaminha ao SSH local (`127.0.0.1:22`); caso contrário, a seleção inspeciona os próximos bytes com `peek` por até 200 ms e escolhe SSH ou VPN local (`127.0.0.1:1194`). O padrão do Azpro é `@Azpro`.

No menu, escolha **[06] ATUALIZAR PELO GITHUB** para buscar o instalador de `Lacasx1/Rag/main`, validar que ele clona `Lacasx1/Rag.git` no branch `main`, recompilar os binários e atualizar o menu. Os serviços que estavam ativos são parados durante a troca e iniciados novamente ao final; as configurações systemd e portas desligadas são preservadas. O instalador reaproveita o cache de compilação em `/var/cache/azpro/cargo-target`, instala dependências somente quando faltam e usa paralelismo limitado pela memória disponível. A primeira compilação ainda pode demorar mais; o tempo varia conforme VPS, rede e cache.

### Menu v2.0

```
╔══════════════════════════════════╗
║       Mpro Menu Free v2.0     ║
╠══════════════════════════════════╣
║                                  ║
║ [01] - CONFIGURAR PORTAS         ║
║ [02] - FECHAR PORTA              ║
║ [03] - REINICIAR PORTA           ║
║ [04] - xHTTP SPLITHTTP (443)    ║
║                                  ║
║ [00] - SAIR                      ║
╚══════════════════════════════════╝
```

O submenu de configuração de portas contém:

```
[01] - ABRIR PORTA
[02] - HCR ABRIR PORTA (8880 / PLAIN)
[03] - HCR INSTALAR / ATUALIZAR SERVIDOR
[04] - SLOW DNS (DNSTT)
```

### Opção 04 — Slow DNS (DNSTT)

A opção **[04] SLOW DNS (DNSTT)** instala o pacote `slowdns-linux-amd64.tar.gz` fornecido no diretório `assets`, na versão compatível com HTTP Custom. Essa versão suporta os tipos `TXT`, `NULL`, `ST`, `FT`, `RX` e `VX`, usando modo automático por padrão para o aplicativo escolher um tipo compatível. O menu gera automaticamente o par de chaves e cria o serviço `slowdns.service`. Na primeira instalação, solicita a porta UDP do Slow DNS (padrão `53`), a porta de destino local (padrão `22`) e o domínio NS. O destino é configurado como `127.0.0.1:<porta>`. A porta 53 é o padrão do pacote e do cliente HTTP Custom; use outra somente se o aplicativo permitir informar uma porta SlowDNS diferente. Depois da instalação, o submenu mostra o status **ATIVO**, permite exibir o domínio, as portas e a chave pública em `server.pub`, ou remover completamente o serviço, as chaves e a configuração. O domínio precisa estar delegado corretamente para o VPS, e a porta UDP 53 precisa estar liberada no firewall do provedor.

### Opção 04 - xHTTP SplitHTTP (Porta 443)

Esta opção é **exclusiva** para o protocolo xHTTP (SplitHTTP) e funciona assim:

1. **Porta fixa 443** - Não pode ser alterada
2. **TLS obrigatório** - Certificado auto-assinado gerado automaticamente
3. **SSH only** - Tunnel para SSH local (127.0.0.1:22)
4. **UDP + QUIC** - Ativados automaticamente
5. **Status HTTP** - Cabeçalho retornado ao cliente (padrão: @Mpro)

### Fluxo do xHTTP

```
Cliente (SocksRevive)          Servidor (Mpro)
       │                              │
       ├── TCP connect :443 ──────────┤
       ├── TLS ClientHello ───────────┤
       │                              ├── TLS handshake (rustls)
       │                              ├── TLS ServerHello
       │                              ├── TLS decodificado
       │                              │
       ├── HTTP/2 GET /ssh/{id} ─────┤
       │                              ├── Sessão criada
       │                              ├── Conecta SSH backend
       │                              ├── Streaming chunked
       │                              │
       │◄── HTTP 200 + chunks ────────┤ (dados SSH do servidor)
       │                              │
       ├── HTTP/2 POST /ssh/{id}/0 ──┤ (dados SSH do cliente)
       │                              ├── Encaminha para SSH backend
       │                              │
       ├── HTTP/2 POST /ssh/{id}/1 ──┤
       │                              ├── Encaminha para SSH backend
```

### Configuração no SocksRevive-XHTTP-DEMO

| Campo | Valor |
|-------|-------|
| Server | IP do servidor Mpro |
| Port | 443 |
| SNI | Qualquer domínio (trust-all) |
| XHTTP Host | IP do servidor ou vazio |
| XHTTP Path | /ssh |
| XHTTP TLS | HABILITADO |
| Username | Usuário SSH |
| Password | Senha SSH |

## Flags do Binário

```
-p PORTA       Porta TCP (padrão: 80)
-s STATUS      Status HTTP (padrão: @Mpro)
-t             Habilitar TLS
-ssh           SSH only (tunnel para 127.0.0.1:22)
-u             Habilitar UDP
-q             Habilitar QUIC
-x             xHTTP mode (força porta 443, TLS, SSH only)
```

## Notas sobre TLS

O TLS na v2.0 usa **terminação local** com `rustls`:

1. O certificado e chave são gerados em `/opt/mpro/`
2. O proxy faz handshake TLS completo com o cliente
3. Os dados decodificados são roteados para o handler correto
4. Para xHTTP: os dados HTTP/2 ficam visíveis após TLS

## Troubleshooting

```bash
# Ver logs
journalctl -u proxy-443.service -f

# Verificar SSH
systemctl status ssh

# Testar TLS
openssl s_client -connect 127.0.0.1:443

# Verificar porta
ss -tlnp | grep 443
```

## Requisitos

- Rust 1.70+
- systemd
- OpenSSH Server (rodando na porta 22)
- OpenSSL (para certificados)
- Porta 443 aberta no firewall

## Opção 07 — Multiprotocolo + Status HTTP + TCP

A opção **[07] MULTIPROTOCOLO + STATUS + TCP** lista as portas numéricas Azpro ativas e permite ativar/desativar o dispatcher de protocolos em cada porta. A tecla **H** abre o seletor HCR por porta; **B** configura BHTTP dentro da opção 7, e **NB — Nova B** configura BHTTP independente por porta. O estado de cada modo fica isolado em marcadores individuais sob `/opt/mpro`.

**Nova B (NB)** ativa o BHTTP apenas na porta escolhida sem ligar o multiprotocolo. O detector dá prioridade a frames HCR válidos quando HCR está habilitado; reconhece tráfego BHTTP raw e upgrades HTTP explicitamente identificados por BHTTP; todo o restante continua no fluxo legado da opção 1. **B** requer o multiprotocolo ativo naquela porta. HCR permanece independente e preserva o roteamento existente. Nenhuma dessas opções abre ou fecha portas. Cada alteração reinicia o serviço da porta e derruba as conexões existentes. Os marcadores são `multiprotocol-<porta>.enabled`, `hcr-<porta>.enabled`, `bhttp-<porta>.enabled` e `bhttp-independent-<porta>.enabled` em `/opt/mpro`; fechar uma porta ou desinstalar remove os marcadores correspondentes. As opções 01–06 permanecem separadas.

Com o modo ligado, o serviço detecta SOCKS4/SOCKS4a, quadros HCR, conexões TLS, WebSocket RFC 6455, SECURITY, HTTP e SSH direto. Cabeçalhos HCR válidos de 62 bytes (opcodes 1–6) são reconhecidos antes do roteamento comum — inclusive quando os bytes iniciais se sobrepõem ao SOCKS4/5 — e encaminhados intactos ao servidor HCR oficial na porta configurada em `/opt/mpro/hcr.port` quando HCR está ON naquela porta. Quadros HCR parciais não são consumidos; handshakes TLS e preâmbulos não reconhecidos também seguem ao servidor HCR quando ON. Com HCR OFF, TLS segue o passthrough legado e tráfego desconhecido usa o fallback SSH/VPN. No HTTP/SSH_PROXY, o dispatcher envia a sequência multi-status esperada pelo cliente (`101 <status>`, `101 <status>`, `200 <status>`), remove os blocos HTTP camuflados do preâmbulo — inclusive payloads encadeadas com `GET`, `GET-` e `UNLOCK` — e mantém o relay bidirecional. Bytes SSH reais que cheguem depois dos decoys são preservados e encaminhados ao `sshd`; os headers HTTP não são encaminhados. O fluxo legado de ABRIR PORTA permanece separado. O texto de status é o configurado na flag `-s`. WebSocket usa os códigos/reason phrases exigidos pelo protocolo. SOCKS4/5 só permitem CONNECT à porta 22; o cliente não pode escolher host ou porta arbitrários.

O relay HCR usa buffers bidirecionais de 128 KiB, janela de recebimento TCP de 512 KiB e envio de 256 KiB. O envio é limitado por `TCP_NOTSENT_LOWAT` em 64 KiB para vencer RTT alto sem acumular uma fila enorme e elevar o ping. Quando o kernel oferece BBR, ele é aplicado por conexão; caso contrário, o congestion control existente é preservado. O servidor HCR é iniciado com até 4096 conexões, 128 sessões e 64 sessões por origem, evitando que testes de upload com várias conexões parem no limite padrão de 32/16. Cada porta com HCR ON recebe uma dependência systemd persistente da unit HCR configurada em `/opt/mpro/hcr.port`, e o proxy tenta reconectar ao backend por até 20 segundos após reinícios. O menu configura `-download-poll-timeout 30s`, acima do keepalive de 20s usado pelo cliente HCR do APK, evitando a corrida que interrompia o upload com EOF. Os frames de download HCR usam 16 KiB, priorizando compatibilidade e estabilidade em clientes HCR e redes móveis.

Para BHTTP, o servidor de cada porta usa SSH local em `127.0.0.1:22`. O modo **B** só ativa o roteamento BHTTP no dispatcher da opção 7; **NB — Nova B** opera independentemente. Upgrades HTTP comuns não são desviados para BHTTP: o pedido precisa indicar `/bhttp`, `Upgrade: bhttp`, `X-BHTTP`, `X-AzPro-BHTTP` ou `X-Protocol: bhttp`. O protocolo raw BHTTP conserva os frames e bytes recebidos para o handler, sem consumi-los durante a detecção.

O estado multiprotocolo é individual por porta, no marcador `/opt/mpro/multiprotocol-<porta>.enabled`; o estado HCR fica em `/opt/mpro/hcr-<porta>.enabled`. Ativar uma porta que não tenha OpenSSH na 22 e, quando aplicável, VPN/OpenVPN na 1194 fará o respectivo protocolo falhar; verifique os serviços locais antes de testar. O listener UDP existente apenas registra datagramas e QUIC continua sem listener funcional; a opção 7 ativa despacho TCP, não transforma esses componentes em serviços UDP/QUIC.

## Opção 08 — Desinstalar Proxy

A opção **[08] DESINSTALAR PROXY** exige execução como root. O menu explica: digite `s` para desinstalar ou `n` para cancelar; somente `s` ou `S` confirma. Ela para e desabilita somente os serviços systemd cuja linha `ExecStart` aponta para os binários Azpro em `/opt/mpro`, remove os links instalados em `/usr/local/bin` quando ainda apontam para o Azpro e apaga os binários, menu, certificados TLS e marcadores BYPASS/legados conhecidos. Não remove OpenSSH, Rust, OpenSSL, regras de firewall nem arquivos desconhecidos que estejam em `/opt/mpro`; se sobrarem arquivos, o diretório é preservado.
