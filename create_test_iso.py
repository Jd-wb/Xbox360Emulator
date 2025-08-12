#!/usr/bin/env python3
"""
Create a test ISO structure with embedded XEX files for testing
This creates a directory structure that simulates an extracted Xbox 360 ISO
"""

import os
import shutil
import zipfile
from create_test_xex import create_test_xex

def create_test_iso_structure():
    """Create a test ISO structure with XEX files"""
    
    # Create test directory
    iso_dir = "test_iso_structure"
    if os.path.exists(iso_dir):
        shutil.rmtree(iso_dir)
    
    os.makedirs(iso_dir)
    
    # Create Xbox 360 ISO directory structure
    content_dir = os.path.join(iso_dir, "Content")
    games_dir = os.path.join(iso_dir, "Games")
    
    os.makedirs(content_dir)
    os.makedirs(games_dir)
    
    # Create some nested directories
    title_id_dir = os.path.join(content_dir, "0000000000000000")
    title_dir = os.path.join(title_id_dir, "0000000000000000")
    os.makedirs(title_dir)
    
    game1_dir = os.path.join(games_dir, "TestGame1")
    game2_dir = os.path.join(games_dir, "TestGame2")
    os.makedirs(game1_dir)
    os.makedirs(game2_dir)
    
    # Create test XEX files in different locations
    create_test_xex(os.path.join(title_dir, "default.xex"))
    create_test_xex(os.path.join(game1_dir, "game.xex"))
    create_test_xex(os.path.join(game2_dir, "launcher.xex"))
    
    # Create a README file
    readme_path = os.path.join(iso_dir, "README.txt")
    with open(readme_path, 'w') as f:
        f.write("Test Xbox 360 ISO Structure\n")
        f.write("==========================\n\n")
        f.write("This is a test structure that simulates an extracted Xbox 360 ISO.\n")
        f.write("It contains 3 test XEX files:\n")
        f.write("- Content/0000000000000000/0000000000000000/default.xex\n")
        f.write("- Games/TestGame1/game.xex\n")
        f.write("- Games/TestGame2/launcher.xex\n\n")
        f.write("You can use this to test the ISO loading functionality in the GUI.\n")
    
    # Create a ZIP file to simulate an ISO
    iso_zip = "test_iso.zip"
    with zipfile.ZipFile(iso_zip, 'w', zipfile.ZIP_DEFLATED) as zipf:
        for root, dirs, files in os.walk(iso_dir):
            for file in files:
                file_path = os.path.join(root, file)
                arc_name = os.path.relpath(file_path, iso_dir)
                zipf.write(file_path, arc_name)
    
    print(f"Created test ISO structure in: {iso_dir}")
    print(f"Created test ISO ZIP: {iso_zip}")
    print(f"Contains {len(os.listdir(iso_dir))} items")
    
    return iso_dir, iso_zip

if __name__ == "__main__":
    create_test_iso_structure() 