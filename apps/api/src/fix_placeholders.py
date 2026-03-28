#!/usr/bin/env python3
import re

def replace_placeholders(match):
    """Replace ? placeholders with $1, $2, etc. in SQL queries"""
    sql_string = match.group(1)
    
    # Count the number of ? placeholders
    count = sql_string.count('?')
    
    if count == 0:
        return match.group(0)
    
    # Replace ? with $1, $2, etc.
    def replacer(m):
        replacer.i += 1
        return f'${replacer.i}'
    replacer.i = 0
    
    new_sql = re.sub(r'\?', replacer, sql_string)
    return f'"{new_sql}"'

# Read the file
with open('db.rs', 'r') as f:
    content = f.read()

# Pattern to match SQL strings (strings that contain SQL keywords and ? placeholders)
# This is a simplified approach - matches strings that start with common SQL keywords
patterns = [
    r'"(SELECT[^"]*\?[^"]*)"',
    r'"(INSERT[^"]*\?[^"]*)"',
    r'"(UPDATE[^"]*\?[^"]*)"',
    r'"(DELETE[^"]*\?[^"]*)"',
]

for pattern in patterns:
    content = re.sub(pattern, replace_placeholders, content)

# Write back
with open('db.rs', 'w') as f:
    f.write(content)

print("Placeholders fixed!")
