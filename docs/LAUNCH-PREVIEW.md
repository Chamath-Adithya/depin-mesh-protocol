# Draft research preview launch

## First audience

Invite a few distributed systems, embedded security and sensor metrology
researchers to reproduce the 18-case demo and review the assumptions. Give
them the exact commit, setup command, decision matrix and a single question:
under what failure patterns would configured domains overcount effectively
independent observations? Invite a second implementation of the frame and
policy with same-input comparisons.

## Before public outreach

- Verify a private disclosure channel and responsible maintainer contact.
- Re-run the checks from a fresh checkout and review the package, CI and license
  files. Obtain at least one independent rerun before claiming replication.
- Publish software scope prominently. Link the reproduced output, failed
  coherent-false case, and pending hardware plan. Any historical performance
  or hardware claim requires the associated logs and documented conditions.

## Outreach sequence

Start with a repository research note linking the demo and open questions.
After the maintainers authorize outreach, offer the same artifact for
distributed systems reading groups and IoT or embedded-security communities.
Choose artifact-evaluation and workshop venues whose scope and rules suit the
work at submission time. Ask distributed systems readers about batch
membership, availability and determinism. Ask IoT labs about measurement
uncertainty, common-mode failures and the ESP32 plan.

Use public, traceable feedback on actual contributions. Track unique
reproductions tied to a commit, independent implementation disagreements,
and submitted bench traces. Record confirmed failures alongside successes and
update claims only when the evidence changes. GitHub Trending is outside the
project's control.
