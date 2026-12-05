## Question

B87, round 03, lead. All gates pass, D1–D3 of round 02 are done (4 of 4 mutants killed), no new lead findings. One scope point is open:

Report 2, finding 2-1 (P3): `site/index.html:63` and `:114` say "up to 3 contract audits" as a fixed limit. After B87 the limit is N from `--rounds`, else `"rounds"` of the profile, else 3. Contract 4 lists only `loop/README.md`, `loop/roles/supervisor.md`, the configurator role and the `work` help; the site came to `main` (27a3e83) after B87 was made, so the list could not name it.

Choose one:

1. (advised) Add the site to B87. Contract 4 gets this text: "4. Update `loop/README.md`, `loop/roles/supervisor.md`, the configurator role, the `work` help and `site/index.html`: the text "Contract audits do not count toward `--rounds`" changes to say that `--rounds` limits each loop on its own, and the site gives the contract audit limit as 3 by default, the same as the review round limit." The developer does one more round for the site text only.
2. Keep B87 as it is: verdict `accepted`, and the site is fixed in a new issue.

Answer 1 or 2.

## Answer

1
