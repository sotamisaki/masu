---
title: "Space around equations"
authors: [{ name: "Example Author", affiliation: "Example University" }]
abstract: |
  Displayed equations between text, under headings and beside one another, for
  inspection. The mathematics is illustrative.
---

# Between paragraphs

A short equation stands between the text that introduces it,

$$
y = a x + b
$$ {#eq:line}

and the text that reads it: $a$ is the slope and $b$ the intercept, as inline
math such as $x_i^2$ leaves the lines of a paragraph where they were.

# Under a heading

$$
e^{i\pi} + 1 = 0
$$

# Tall formulas

A fraction with an integral, then a sum with limits.

$$
\frac{1}{\sqrt{2\pi}} \int_{-\infty}^{\infty} e^{-x^2 / 2} \, dx = 1
$$

$$
\sum_{k=1}^{n} k^2 = \frac{n (n + 1) (2n + 1)}{6}
$$

The two form a run. A matrix and a definition by cases follow.

$$
\begin{pmatrix} a_{11} & a_{12} & a_{13} \\ a_{21} & a_{22} & a_{23} \\ a_{31} & a_{32} & a_{33} \end{pmatrix}
\begin{pmatrix} x_1 \\ x_2 \\ x_3 \end{pmatrix}
= \begin{pmatrix} b_1 \\ b_2 \\ b_3 \end{pmatrix}
$$

$$
|x| = \begin{cases} x & x \ge 0 \\ -x & x < 0 \end{cases}
$$

# A derivation on several lines

The lines of one derivation sit closer than what surrounds it.

$$
\begin{aligned}
(a + b)^2 &= (a + b)(a + b) \\
&= a^2 + 2ab + b^2
\end{aligned}
$$ {#eq:square}

@eq:square has one number for both lines.

## 日本語の本文と数式

二次方程式 $ax^2 + bx + c = 0$ の解は次の式で与えられる。

$$
x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}
$$

ここで $a \neq 0$ とする。

## A formula wider than usual

$$
f(x) = a_0 + a_1 x + a_2 x^2 + a_3 x^3 + a_4 x^4 + a_5 x^5 + a_6 x^6 + a_7 x^7 + a_8 x^8 + a_9 x^9 + a_{10} x^{10}
$$

## Heading after an equation
The text goes on.
