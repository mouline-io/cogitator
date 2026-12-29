## TLDR

<!-- Keep each bullet short and concrete: one line, roughly 10 words max
     Written for humans, not AI agents -->

Problem this solves:

- <blah>
- ...

How it solves it:

- <blah>
- ...

## User Flow

<!-- Two ordered lists, Before and After, walking the same user through the same task, written strictly from that user's seat
     Describe the person using Cogitator and the task they want to complete.
     Read the linked public issue first so the flow reflects what users actually experienced.
     Lead each list with one plain sentence saying where the flow fails (Before) or succeeds (After), then number the steps
     Every step is something the user does or observes: the message they sent and what came back, the page URL and what is on screen, or the HTTP method, URL, and response (status code, error text)
     No internals: never name functions, files, DB tables, or code paths
     Keep the two lists step-for-step identical until they diverge, so the changed step is obvious
     If the change has a security or authorization consequence, end each list with what another user could or could no longer do
     Regenerate this section whenever new commits change the PR's behavior, so it never describes an older revision -->

Before: <where the flow fails>

1. ...

After: <where the flow succeeds>

1. ...

## Relevant issues

<!-- Link only public issues, for example “Fixes #123”. Leave blank if none apply. -->

## Pre-Submission checklist

- [ ] I have added meaningful tests
- [ ] The tests covering my change pass locally
- [ ] My PR passes all required CI checks
- [ ] My PR's scope is as isolated as possible; it only solves 1 specific problem

## Screenshots / Proof of Fix

<!-- This repository is public. Use synthetic inputs. Remove personal details, private paths, credentials, transcripts and internal links from all evidence.
     Screenshots, recordings, or commands + output showing the change working end-to-end against a real running instance, no mocks. Unit test output alone is not enough
     Show ONLY the latest run: capture Before at the merge base and After at the PR's current tip. When new commits change behavior, replace this section with a fresh run instead of stacking it on older ones
     Shared setup (config, payloads) goes above Before. Before and After each name the commit hash they were captured at, with the same case names in the same order on both sides and numbered steps (command, observed output) under every case. With a single case, drop the case headings
     For bug fixes: Before shows the reproduction, After shows the same steps passing
     For new features: Before shows the capability missing, After shows it working
     For UI changes: before/after screenshots under the same headings -->

### Before (<hash>)

#### <case 1>

1. ...

### After (<hash>)

#### <case 1>

1. ...

## After the deploy

<!-- What a person would check in production once this deploys, one numbered item each
     Each one a step can run with read access to GitHub and plain GETs to public addresses: a command and what it must print, or an address and what it must answer
     "An operator checks" with no command or address is not a check
     Write "None" when there is nothing to check -->

1. ...

## Type

<!-- Keep only the ones that apply -->

🆕 New Feature
🐛 Bug Fix
🧹 Refactoring
📖 Documentation
🚄 Infrastructure
✅ Test

## Caveats (if any)

<!-- One line per bullet, roughly 10 words max
     Known limitations, follow-up work, deploy steps, or anything a reviewer should watch out for
     Leave empty if there are none -->

### Final Attestation

- [ ] The tests check the right things, including the edge cases, and regressions in real-world use are not possible after this PR
