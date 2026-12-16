# License and distribution intent

Status: **PolyForm Noncommercial License 1.0.0 recorded on 2026-12-16; P0-C legal review remains pending before public distribution**

On 2026-12-16 the product owner chose the **PolyForm Noncommercial License
1.0.0** for Fruitboard. The canonical license text is committed verbatim as
[LICENSE](LICENSE), fetched from the PolyForm Project's official plain-text
source at
<https://polyformproject.org/licenses/noncommercial/1.0.0.txt> (license page:
<https://polyformproject.org/licenses/noncommercial/1.0.0>). The source code is
public, but this is a noncommercial source-available license rather than an
open-source license.

## Permissions and restrictions

PolyForm Noncommercial 1.0.0 permits:

- viewing the source code;
- using the software for noncommercial purposes, including personal use and use
  by charitable, educational, research, public-safety, health, environmental,
  and government organizations as defined in the license;
- modifying the software and making new works for noncommercial purposes;
- distributing copies, including with changes and new works, subject to the
  license's notice and license-text conditions.

It forbids:

- commercial use;
- selling the software or copies of it;
- using the software in a paid application.

This is an engineering summary of the owner's recorded choice, not legal advice;
the [LICENSE](LICENSE) text controls.

## PyFLP and parser distribution

PyFLP and pyflp-community are GPL-3.0 and remain **test-time oracles only**.
They must never be added as an application dependency, bundled sidecar, or
installer artifact, and must never ship in installers or any other distributed
binary. The replaceable `FlpParser` boundary remains isolated, and any parser
shipped with Fruitboard must be independent of PyFLP unless a separate review
explicitly approves a different licensing path.

## Pending legal review (P0-C)

Recording the license choice does not by itself close gate P0-C. Before any
public binary or installer is distributed, the pending P0-C legal review must
confirm the license and distribution obligations, and the decision must be
recorded in an amended ADR-002 where required. Until that review is complete,
no public binary or installer may be distributed, and PyFLP remains excluded
from every installer and release.
