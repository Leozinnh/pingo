# Assinatura digital do Pingo (code signing)

Assinar o `Pingo.exe` e o instalador reduz os avisos do SmartScreen e de
antivírus no Windows. **Não é obrigatório** pra gerar o instalador — o
`npm run instalador` continua funcionando sem assinatura nenhuma.

> **Não resolve PC de empresa.** Em máquinas com EDR/política corporativa, o
> bloqueio costuma ser da *técnica* (Digispark se passando por teclado +
> `irm | iex`), não da falta de assinatura. Assinar ajuda no PC comum, não ali.

## Certificado recomendado (código aberto, pessoa física, Brasil)

**Certum Open Source Code Signing na nuvem (SimplySign)** — ~US$ 58/ano.

- Aceita pessoa física internacional em projeto open-source não comercial.
- É **na nuvem**: a chave privada fica no Certum, nunca no disco nem no GitHub.
- Precisa do app **SimplySign Desktop** rodando na hora de assinar — ele expõe
  o certificado no repositório de certificados do Windows, e o `signtool`
  (que o Tauri chama) usa a chave pelo thumbprint.

Depois de março/2026 o certificado passa a valer no máximo ~460 dias.

## Como ligar (quando tiver o certificado)

A config de assinatura fica separada em
[`../tauri.assinatura.json`](../tauri.assinatura.json) pra não misturar com o
build normal. Nada ali é segredo: o **thumbprint** é só a impressão digital
pública do certificado — pode ficar no repositório.

1. Instale e abra o **SimplySign Desktop** e faça login (fica rodando na
   bandeja). Isso coloca o certificado no repositório do Windows.
2. Descubra o thumbprint (impressão digital) do certificado:
   ```powershell
   Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert |
     Select-Object Subject, Thumbprint
   ```
3. Cole o valor em `tauri.assinatura.json`, no campo `certificateThumbprint`
   (sem espaços).
4. Gere o instalador **assinado**:
   ```powershell
   npm run instalador:assinado
   ```

O mesmo certificado assina os três de uma vez: `Pingo.exe`, o instalador NSIS
e o desinstalador. O carimbo de tempo (`timestampUrl`) garante que a
assinatura continua válida mesmo depois que o certificado expirar.

- `npm run instalador` → build normal, **sem** assinar (o de hoje).
- `npm run instalador:assinado` → build **assinado** (precisa do passo acima).

Doc oficial: https://v2.tauri.app/distribute/sign/windows/
