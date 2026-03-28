#!/usr/bin/env python3
import re

# Read the file
with open('db.rs', 'r') as f:
    content = f.read()

# Fix table names (singular to plural)
replacements = [
    # Table names
    (r'\bFROM product\b', 'FROM products'),
    (r'\bINTO product\b', 'INTO products'),
    (r'\bUPDATE product\b', 'UPDATE products'),
    (r'\bFROM generation_task\b', 'FROM generation_tasks'),
    (r'\bINTO generation_task\b', 'INTO generation_tasks'),
    (r'\bUPDATE generation_task\b', 'UPDATE generation_tasks'),
    (r'\bFROM creative_strategy\b', 'FROM creative_strategies'),
    (r'\bINTO creative_strategy\b', 'INTO creative_strategies'),
    (r'\bFROM asset\b', 'FROM assets'),
    (r'\bINTO asset\b', 'INTO assets'),
    (r'\bUPDATE asset\b', 'UPDATE assets'),
    
    # Parameter placeholders (? -> $1, $2, etc)
    # This is more complex, need to count ? in each query
]

for old, new in replacements:
    content = re.sub(old, new, content)

# Write back
with open('db.rs', 'w') as f:
    f.write(content)

print("Table names fixed!")
