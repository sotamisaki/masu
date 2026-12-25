---
title: "Equations in narrow columns"
columns: 2
---

# Displays

Inline math such as $\sum_{i=1}^{n} x_i^2$ or $\frac{a}{b}$ should not push
lines far apart.

$$
\mathbf{M} = \begin{pmatrix} 1 & 0 & 0 & 0 \\ 0 & \frac{1}{2} & 0 & 0 \\ 0 & 0 & \frac{1}{3} & 0 \\ 0 & 0 & 0 & \frac{1}{4} \end{pmatrix}
$$ {#eq:matrix}

$$
\begin{aligned}
f(x) &= (x + 1)^4 \\
     &= x^4 + 4x^3 + 6x^2 + 4x + 1 \\
     &\ge 0
\end{aligned}
$$ {#eq:steps}

A formula that is a little too wide for a column is set smaller:

$$
L(\theta) = \sum_{i=1}^{n} \log p(y_i \mid x_i, \theta) - \lambda \sum_{j=1}^{d} \theta_j^2 + \text{const}
$$ {#eq:wide}

$$
\frac{\partial L}{\partial \theta_j} = 0
$$

$$
P(A \mid B) = \frac{P(B \mid A) P(A)}{P(B)}
$$

where @eq:matrix, @eq:steps and @eq:wide are referred to by number.
