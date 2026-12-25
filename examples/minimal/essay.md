---
theme: minimal
title: "On Reading a Page Twice"
authors: "Robin Sample"
date: "2026-02-20"
abstract: |
  A short, invented essay about why a document that can be rebuilt is easier
  to trust than one that can only be read.
---

## The second reading

The first time we read a page, we read what it says. The second time, after a
change, we read to find out whether it still says the same thing. That second
reading is slow and dull, and it is where mistakes get through, because
attention is spent on text that did not move.

A file that can be rebuilt from its sources changes the question. If the same
inputs give the same bytes, then an unchanged input cannot have changed the
page, and the reader may look only where the sources differ.

## What has to be written down

Very little, as it turns out. The words are already written down. What is
usually missing is everything else: which fonts were used, which version of the
program ran, and which settings it was given.

> A document is finished when another person can make it again.

None of this makes a claim true. It only means that two people who disagree
are at least looking at the same page.

## A modest habit

Keep the sources together. Name the version. Build from a clean directory once
in a while, and compare the result with the file you handed out. The day the
two differ is a good day to find out why.[^habit]

[^habit]: Comparing hashes takes a second. Reading the pages again takes an
    afternoon.
