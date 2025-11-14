import json
import pprint
from collections import defaultdict


def get_field_types(data: dict):
    fields = defaultdict(set)
    for bird in data:
        for field in bird:
            val = bird[field]
            if isinstance(val, dict):
                for key in val:
                    fields[key].add(type(val[key]))

            else:
                if field == "Wetland" and isinstance(val, int):
                    print(bird)
                fields[field].add(type(val))
    pprint.pprint(fields)


if __name__ == "__main__":
    with open("data/master.json", "r") as file:
        get_field_types(json.load(file))
