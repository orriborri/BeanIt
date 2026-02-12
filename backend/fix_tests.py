#!/usr/bin/env python3
"""
Script to add missing fields to CreateBrewRequest test initializations
"""

import re

def fix_create_brew_request(content):
    """Add missing fields to CreateBrewRequest initializations"""
    
    # Pattern to match CreateBrewRequest blocks
    pattern = r'(let request = CreateBrewRequest \{[^}]+?tasting_notes: [^,\n]+)'
    
    def add_missing_fields(match):
        block = match.group(1)
        
        # Check if fields are already present
        has_rating = 'rating:' in block
        has_feedback = 'feedback:' in block
        has_suggestions = 'suggestions:' in block
        has_is_template = 'is_template:' in block
        has_coffee_amount = 'coffee_amount:' in block
        has_coffee_water_ratio = 'coffee_water_ratio:' in block
        
        # Add missing fields before tasting_notes
        additions = []
        if not has_coffee_amount:
            additions.append('            coffee_amount: None,')
        if not has_coffee_water_ratio:
            additions.append('            coffee_water_ratio: None,')
        if not has_rating:
            additions.append('            rating: None,')
        if not has_feedback:
            additions.append('            feedback: None,')
        if not has_suggestions:
            additions.append('            suggestions: None,')
        if not has_is_template:
            additions.append('            is_template: None,')
        
        if additions:
            # Insert before tasting_notes
            block = re.sub(
                r'(\s+)(tasting_notes:)',
                '\n' + '\n'.join(additions) + '\n\\1\\2',
                block
            )
        
        return block
    
    return re.sub(pattern, add_missing_fields, content, flags=re.DOTALL)

# Read the file
with open('src/models/mod.rs', 'r') as f:
    content = f.read()

# Fix the content
fixed_content = fix_create_brew_request(content)

# Write back
with open('src/models/mod.rs', 'w') as f:
    f.write(fixed_content)

print("Fixed CreateBrewRequest initializations in src/models/mod.rs")
