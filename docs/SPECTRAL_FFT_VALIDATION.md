# Validação numérica da FFT

## Objetivo

Este conjunto de testes verifica a implementação radix-2 Cooley–Tukey utilizada pelo módulo `frontend/spectral.html`. Os testes extraem e executam a própria função JavaScript da página, evitando manter uma segunda implementação de FFT como objeto de validação.

## Casos cobertos

1. **Impulso unitário:** a magnitude da DFT deve ser 1 em todos os bins.
2. **Sinal constante:** a componente DC deve concentrar a amplitude; os demais bins devem ser aproximadamente zero.
3. **Senoide em bin conhecido:** o pico deve ocorrer no bin esperado, com magnitude não normalizada igual a (A N/2) para senoide real de amplitude (A).
4. **Duas senoides:** os dois componentes devem aparecer nos bins configurados, sem energia relevante em um bin de controle.
5. **Pré-condição radix-2:** a configuração de produção utiliza N = 1024, potência de dois.
6. **PSD de Welch:** para uma senoide sintética de frequência conhecida, a potência integrada estimada deve se aproximar da variância teórica do sinal, dentro de uma tolerância definida.

## Execução local

Requer Node.js e não requer dependências externas:

```bash
node --test tests/spectral_fft.test.cjs
```

O workflow `.github/workflows/spectral-fft.yml` executa os mesmos testes em pushes, pull requests que alterem os arquivos relevantes e acionamento manual.

## Limitações

- Os testes verificam a rotina FFT, não validam por completo a cadeia de aquisição, janela Hann, estimativa de amplitude unilateral, geração sintética ou interpretação fisiológica.
- A função FFT pressupõe comprimento potência de dois. A interface atualmente fixa N = 1024.
- Tolerâncias numéricas são apropriadas para os sinais sintéticos e tamanhos usados; não constituem validação clínica.
- Uma próxima etapa metodológica é comparar o espectro e a densidade espectral de potência com uma implementação independente (por exemplo, NumPy/SciPy), além de testar sinais fora de bin, vazamento espectral e diferentes janelas.

## Interpretação para pesquisa

Os testes demonstram verificação computacional básica do núcleo algorítmico. Não demonstram validade fisiológica, desempenho em sinais adquiridos, nem utilidade clínica. Qualquer estudo com dados reais exige protocolo de aquisição, caracterização do sensor, controle de artefatos, aprovação ética quando aplicável e supervisão especializada.
