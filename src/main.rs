fn main() {
    let cell_types: [&str; 4] = ["T cell", "B cell", "T cell", "Monocyte"];
    let genes: [&str; 3] = ["CD3D", "MS4A1", "LYZ"];

    let n_cells: usize = cell_types.len();
    let n_genes: usize = genes.len();

    println!(
        "scPeek | synthetic demo | {} cells × {} genes",
        n_cells, n_genes
    );
}
