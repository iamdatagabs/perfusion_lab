# Spectral Hemodynamics — especificação do módulo

## Objetivo

Demonstrar análise espectral de sinais de fluxo sintéticos associados a um cenário didático de perfusão. O módulo complementa os modelos ODE/PDE do PerfusionLab com uma etapa de processamento de sinais no domínio da frequência.

**Página interativa:** [frontend/spectral.html](../frontend/spectral.html)

## Pergunta exploratória

Como a frequência fundamental, a amplitude pulsátil e a presença de componentes harmônicos alteram a representação espectral de uma curva sintética de fluxo?

Esta pergunta é computacional e didática. Não implica que os descritores calculados sejam biomarcadores, medidas de desempenho de equipamentos ou indicadores de adequação de perfusão.

## Método implementado

1. Gerar N = 1024 amostras de fluxo artificial a uma frequência de amostragem Fs = 100 Hz.
2. Construir a curva como combinação configurável de componente fundamental, segundo ao quarto harmônicos e ruído determinístico.
3. Remover a média e aplicar janela de Hann para reduzir a descontinuidade nas bordas do segmento.
4. Calcular a FFT radix-2 Cooley–Tukey em JavaScript, com complexidade O(N log N).
5. Exibir a curva temporal e o espectro unilateral de amplitude.
6. Exportar as amostras sintéticas em CSV para análise externa e reprodutibilidade.

A resolução nominal em frequência é Fs/N, aproximadamente 0,0977 Hz. O módulo apresenta magnitudes em unidades de fluxo (L/min) e identifica a frequência do maior bin no intervalo visualizado.

## Parâmetros

| Parâmetro | Faixa | Interpretação |
|---|---:|---|
| Frequência fundamental | 40–140 bpm | Frequência de oscilação usada na geração |
| Fluxo médio | 2–7 L/min | Deslocamento vertical do sinal |
| Amplitude pulsátil | 0–90% | Escala da componente oscilatória |
| Ruído | 0–20% | Perturbação determinística para reprodutibilidade |
| Forma de onda | 3 cenários | Controle dos harmônicos inseridos |

## Métricas demonstrativas

- Frequência dominante: frequência do maior bin espectral exibido até 10 Hz.
- Amplitude fundamental: magnitude do bin mais próximo da frequência configurada.
- Fluxo médio: média aritmética das amostras no domínio do tempo.
- Razão harmônica: soma das magnitudes dos bins mais próximos do segundo ao quinto harmônico, dividida pela magnitude fundamental.

A razão harmônica é uma estatística interna desta demonstração, não uma métrica clínica validada ou padronizada.

## Verificações e limitações

- A implementação FFT utiliza entrada com tamanho potência de dois (1024).
- A janela de Hann reduz leakage espectral, mas altera a resolução efetiva e a amplitude observada.
- A frequência de amostragem define a frequência de Nyquist (50 Hz).
- O sinal não inclui dinâmica de bomba, circuito real, resposta de sensores, turbulência, propriedades reológicas ou interação paciente-equipamento.
- Não foram realizados estudos de validade externa, calibração instrumental ou validação clínica.
- Nenhum dado de paciente é coletado ou processado.

## Próximas etapas de pesquisa

1. Criar testes unitários para a FFT com sinais de frequência e amplitude conhecidas.
2. Comparar a implementação com NumPy/SciPy e documentar erro numérico.
3. Estudar filtragem, detrending, janelamento e estimativa de densidade espectral de potência (Welch).
4. Investigar métricas de variabilidade e coerência entre fluxo e pressão em sinais experimentais devidamente autorizados e anonimizados.
5. Definir protocolo de aquisição, unidades, calibração, frequência de amostragem e critérios de qualidade antes de qualquer estudo com dados reais.
6. Avaliar com especialista em perfusão e engenharia biomédica a plausibilidade fisiológica das hipóteses e a relevância das variáveis.

## Reprodutibilidade

O gerador utiliza ruído determinístico e parâmetros explícitos. A exportação CSV registra tempo em segundos e fluxo em L/min. Para reproduzir uma configuração, registrar os valores dos controles e a versão do repositório.

## Aviso

O PerfusionLab é um protótipo acadêmico/educacional. Não é dispositivo médico, sistema de suporte à decisão clínica ou substituto da avaliação de profissionais habilitados. Os resultados não devem ser utilizados para orientar assistência, ajustar equipamentos ou definir parâmetros em pacientes.


## Densidade espectral de potência pelo método de Welch

O módulo também estima a densidade espectral de potência (PSD) por média de periodogramas segmentados (Welch). A configuração demonstrativa utiliza segmentos de 256 amostras, sobreposição de 128 amostras (50%) e janela Hann. Cada segmento tem sua média removida antes da aplicação da janela e da FFT.

Para cada segmento, a estimativa bilateral é normalizada pela frequência de amostragem e pela energia da janela; em seguida, é convertida para espectro unilateral, dobrando os bins interiores. Os periodogramas são então promediados. A unidade apresentada é (L/min)²/Hz.

A PSD responde a uma pergunta diferente do espectro de amplitude: descreve como a potência/variância do sinal se distribui em frequência. A potência integrada em frequência pode ser comparada à variância do sinal, respeitadas as convenções de normalização e os efeitos de segmentação/janelamento.

**Limitações:** a configuração fixa de segmento e sobreposição é didática, não otimizada para dados fisiológicos específicos. O estimador supõe segmentos suficientemente comparáveis; mudanças rápidas, não estacionariedade, artefatos e tendências podem alterar a interpretação. O gráfico limita a visualização a 0–10 Hz, embora a estimativa seja calculada até a frequência de Nyquist. A implementação ainda requer validação independente abrangente antes de uso em pesquisa com sinais reais.


## Análise cruzada entre fluxo e pressão sintéticos

A página inclui um segundo sinal artificial de pressão, derivado da curva de fluxo por uma transformação linear com acoplamento ajustável, atraso temporal configurável e perturbação determinística adicional. A pressão tem uma linha de base arbitrária de 80 mmHg; a escala e a linha de base são parâmetros gráficos didáticos, não calibração de transdutor nem modelo hemodinâmico validado.

A estimativa cruzada usa os mesmos segmentos de 256 amostras, sobreposição de 128 amostras e janela Hann. Em cada segmento são calculados os autoespectros de Q e P e o espectro cruzado complexo, que são promediados antes do cálculo da coerência:

\[
C_{QP}(f)=\frac{|S_{QP}(f)|^2}{S_{QQ}(f)S_{PP}(f)}
\]

A fase cruzada é calculada como \(\arg(S_{QP}(f))\), adotando explicitamente \(S_{QP}=X_Q\,\overline{X_P}\). Com essa convenção, o atraso sintético de P em relação a Q aparece como fase positiva para uma componente senoidal. A coerência é limitada numericamente ao intervalo [0, 1] para evitar pequenas ultrapassagens decorrentes de arredondamento.

**Interpretação:** coerência elevada indica associação linear consistente entre os sinais em determinada frequência dentro do estimador e do conjunto sintético. Não demonstra causalidade, acoplamento fisiológico real ou relação de pressão-fluxo em pacientes. O número de segmentos é pequeno e a configuração serve para validar o processamento, não para inferência fisiológica.

### Testes adicionais

Os testes numéricos verificam coerência aproximadamente unitária e fase nula para sinais idênticos, além da recuperação da fase esperada para um atraso conhecido entre duas senoides. Esses testes complementam as verificações da FFT e da integração da PSD de Welch. Ainda são necessários testes independentes com bibliotecas de referência e dados experimentais autorizados antes de qualquer estudo fisiológico.
