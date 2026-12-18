# Decision costs and manual review

A ceramic inspection station supplies a calibrated posterior probability $p$ that a part is defective. Accepting a defective part costs $m$; rejecting a good part costs $f$; perfect manual review costs $r$. Correct automated decisions have no loss. The three conditional risks are $mp$, $f(1-p)$, and $r$. The smallest wins; ties favor accept, then reject, then review. “Reject” discards the part; “review” is the classifier's abstention action.

The implementation scales out the common posterior denominator and compares exact integer risk numerators. Toy input ranges keep the Rust arithmetic bounded; external values would require validation and checked arithmetic.

From the repository root:

```sh
python3 labs/bayes_review.py
python3 labs/bayes_review.py --test
rustc --edition=2021 -D warnings labs/bayes_review.rs -o /tmp/bayes_review
/tmp/bayes_review
/tmp/bayes_review --test
```

Both demos accept at 1/10, request review at 4/10, and reject at 8/10. Each test performs 9,728 comparisons against posterior-threshold inequalities, including ties and endpoint posteriors. Raise review cost from 1 to 3 and see whether any review region is left. Review only makes sense when the cost includes real inspection delay and reviewer errors; the model sets those errors to zero.
