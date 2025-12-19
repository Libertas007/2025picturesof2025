# 2025 pictures of 2025

I used this (vibe-coded) program to generate a photo mosaic **2025 pictures of 2025**. It's using the fact that 2025 is a square number so it can generate a pretty square mosaic.

## Features and usage

After building, you'll be prompted to enter the operation you want.

### Image resizing

The first option is image resizing. It converts the images in the `images` folder and converts them into a small square image of size `250` pixels (can be changed in the program) to the `small` directory.

Note that the images may get rotated.

### Image rotation

To correct the rotations, add a specific suffix to the files in the `small` directory:

1. `_RR`: rotate 90° to the right
1. `_RL`: rotate 90° to the left
1. `_RU`: rotate 180°

Files without those suffixes won't be affected.

### Hue calculation

To nicely arrange the images, the program computes the average hue of the image. The colors are converted into HSV and then a weighed average of `H` is calculated where `S*V` is the weight. It is calculated for each image separately and then stored to a `hues.csv` file.

### Image mosaic generation

To form the mosaic, this function sorts the images by their hue (ascending) and then arranges them to a 45x45 grid of tiles where each tile is 250x250 pixels large. The result is outputted to a `output.jpg` file.

### Color mosaic generation

For some fun you can use this function to generate a 45x45 tile mosaic of colors defined in the `colors.txt` file. The result is outputted to a `mosaic.jpg` file.
