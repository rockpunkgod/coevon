import os
RATE = 1
def create(total: int, people: int) -> int:
    try:
        return total // people
    except ValueError:
        pass
    return int(os.environ.get("RATE", "1"))
