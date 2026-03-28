#!/usr/bin/env python3
import re

# Read the file
with open('db.rs', 'r') as f:
    content = f.read()

# Fix field names
replacements = [
    # generation_tasks: task_type -> type
    (r'\btask_type\b', 'type'),
    
    # creative_strategies: remove platform, locale, status, updated_at from INSERT/UPDATE queries
    # This is complex, need to handle case by case
    
    # prompt_template -> prompt_templates
    (r'\bprompt_template\b', 'prompt_templates'),
]

for old, new in replacements:
    content = re.sub(old, new, content)

# Write back
with open('db.rs', 'w') as f:
    f.write(content)

print("Field names fixed!")
