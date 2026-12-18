# Start here

An independent companion to Richard O. Duda and Peter E. Hart’s *Pattern Classification and Scene Analysis*, Wiley-Interscience, 1973 (ISBN 0-471-22361-1). It follows the [original print contents](https://www.gbv.de/dms/hebis-darmstadt/toc/32595522.pdf), not the 2001 *Pattern Classification* by Duda, Hart, and Stork.

## Two problems hidden in one picture

A ceramic plate on a conveyor can be examined for defects. A classifier needs a feature vector and an action cost. A scene analyzer must first decide which edges belong to the same plate and whether a size change comes from the object or the camera. The parts of the book meet at that interface.

![A scene is represented as regions and features before an action is selected](../assets/pipeline.svg)

## Bayes review lab

Compare accepting or rejecting a ceramic item with paying for a separate inspection. The cost of abstaining can make inspection optimal even when one label is more probable than the other. The example assumes a fixed known cost and that the extra inspection settles the class.

- [Python implementation](../labs/bayes_review.py)
- [Rust implementation](../labs/bayes_review.rs)
- [Lab instructions](../labs/README.md)
