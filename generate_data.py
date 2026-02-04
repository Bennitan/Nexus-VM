import csv
import random

def generate_matrix_csv(filename, rows, cols):
    with open(filename, 'w', newline='') as f:
        writer = csv.writer(f)
        for _ in range(rows):
            # Generating random floats between -1.0 and 1.0
            row = [round(random.uniform(-1.0, 1.0), 4) for _ in range(cols)]
            writer.writerow(row)
    print(f"Created {filename} with {rows}x{cols} elements.")

# Create a 500x500 input matrix and a 500x500 weight matrix
generate_matrix_csv('data.csv', 500, 500)
generate_matrix_csv('weights.csv', 500, 500)