import re
from z3 import Real, Optimize, sat

at_regex = re.compile(r"(\w+) is at (([-+]?)(\d+)),(([-+]?)(\d+))")
from_regex = re.compile(r"(\w+) is (([-+]?)(\d+)),(([-+]?)(\d+)) from (\w+)")
between_regex = re.compile(r"(\w+) is between (\w+) and (\w+)")


def parse_line(line):
    if match := at_regex.fullmatch(line.strip()):
        name, x, y = match.group(1, 2, 5)
        return Real(f"{name}_x") == int(x), Real(f"{name}_y") == int(y)

    if match := from_regex.fullmatch(line.strip()):
        name, dx, dy, reference = match.group(1, 2, 5, 8)
        return (
            Real(f"{name}_x") == Real(f"{reference}_x") + int(dx),
            Real(f"{name}_y") == Real(f"{reference}_y") + int(dy),
        )

    if match := between_regex.fullmatch(line.strip()):
        name, first, second = match.group(1, 2, 3)
        return (
            2 * Real(f"{name}_x") == Real(f"{first}_x") + Real(f"{second}_x"),
            2 * Real(f"{name}_y") == Real(f"{first}_y") + Real(f"{second}_y"),
        )

    raise ValueError(f"Unrecognized line format: {line!r}")


def main():
    print("Day 07: Part 2")

    opt = Optimize()
    with open("./src/inputs/day07_input.txt") as f:
        for line in f:
            opt.add(*parse_line(line))

    status = opt.check()
    if status != sat:
        raise RuntimeError(f"Could not solve location equations: {status}")

    model = opt.model()

    print(f"Part 2: x,y = {model[Real('X_x')]},{model[Real('X_y')]}")

if __name__ == "__main__":
    main()