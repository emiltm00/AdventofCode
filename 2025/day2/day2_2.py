import re

with open("input.txt", "r") as file:
    ranges = file.read().split(",")
    
numbers = []
result = 0
for i in range(len(ranges)):
    numbers.append(ranges[i].split("-"))
    a = int (numbers[i][0])
    b = int (numbers[i][1])
    pattern = re.compile(r"^([1-9]\d*)(\1)+$")
    for id in range(a, b + 1):
        if pattern.search(str(id)):
            print(id)
            result += id
print(f"Result: {result}")