"""Binary Bayes decisions with a manual review option."""
import sys
from fractions import Fraction


def decide(n, d, miss, false_alarm, review):
    # Risks of accept, reject, and review share denominator d.
    risks = (n * miss, (d - n) * false_alarm, d * review)
    return min(range(3), key=risks.__getitem__)


def main():
    if "--test" in sys.argv:
        count = 0
        for d in range(1, 17):
            for n in range(d + 1):
                for m in range(1, 5):
                    for f in range(1, 5):
                        for r in range(4):
                            p = Fraction(n, d)
                            # Independent oracle: pairwise thresholds, normalized.
                            if p <= min(Fraction(f, m + f), Fraction(r, m)):
                                want = 0
                            elif p >= 1 - Fraction(r, f):
                                want = 1
                            else:
                                want = 2
                            assert decide(n, d, m, f, r) == want
                            count += 1
        print(f"passed {count} threshold comparisons")
    else:
        for n in (1, 4, 8):
            print(f"{n}/10: {('accept', 'reject', 'review')[decide(n, 10, 5, 3, 1)]}")


if __name__ == "__main__":
    main()
