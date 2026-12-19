# Security policy

Use GitHub's **private vulnerability reporting** on the repository (Security tab → *Report a
vulnerability*), never a public issue. Only the latest release is supported.

What matters most here: `shitae` and `shitae-gen` read documents that may come from someone else.
A document that runs code in the editor, writes outside the files named on the command line, or
makes `shitae-gen` print code the design does not show is a vulnerability.
