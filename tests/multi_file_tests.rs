//! Integration tests for batch NetCDF processing through the CLI.

use ndarray::Array2;
use netcdf::{create, open};
use std::path::Path;
use std::process::{Command, Output};
use tempfile::tempdir;

fn create_input(path: &Path, values: [f32; 4]) {
    let mut file = create(path).expect("Failed to create input file");
    file.add_dimension("time", 2)
        .expect("Failed to add time dimension");
    file.add_dimension("x", 2)
        .expect("Failed to add x dimension");

    let mut variable = file
        .add_variable::<f32>("temperature", &["time", "x"])
        .expect("Failed to add temperature variable");
    let data = Array2::from_shape_vec((2, 2), values.to_vec())
        .expect("Failed to create input array");
    variable
        .put(data.view(), ..)
        .expect("Failed to write input data");
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "CLI failed.\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

fn assert_mean_output(path: &Path, expected: &[f32]) {
    let file = open(path).expect("Failed to open output file");
    let expected_name = "temperature";

    let variable = file.variable(expected_name).unwrap_or_else(|| {
        let names: Vec<String> = file.variables().map(|v| v.name()).collect();

        panic!(
            "Missing variable '{expected_name}' in '{}'. Found variables: {names:?}",
            path.display()
        );
    });

    assert_eq!(variable.dimensions().len(), 1);
    assert_eq!(variable.dimensions()[0].name(), "x");
    assert_eq!(variable.dimensions()[0].len(), expected.len());

    let actual = variable
        .get_values::<f32, _>(..)
        .expect("Failed to read output data");
    assert_eq!(actual.as_slice(), expected);
}

#[test]
fn test_multiple_inputs_with_corresponding_output_filenames() {
    let directory = tempdir().expect("Failed to create temporary directory");
    let january = directory.path().join("january.nc");
    let february = directory.path().join("february.nc");
    let january_output = directory.path().join("first_result.nc");
    let february_output = directory.path().join("second_result.nc");

    // Distinct data verifies that outputs correspond to inputs in order.
    create_input(&january, [1.0, 3.0, 5.0, 7.0]);
    create_input(&february, [10.0, 20.0, 30.0, 40.0]);

    let output = Command::new(env!("CARGO_BIN_EXE_ru_ne_vis"))
        .arg("--file")
        .arg(&january)
        .arg(&february)
        .args(["--mean", "temperature:time", "--output-netcdf"])
        .arg(&january_output)
        .arg(&february_output)
        .output()
        .expect("Failed to run RuNeVis");

    assert_success(&output);
    assert_mean_output(&january_output, &[3.0, 5.0]);
    assert_mean_output(&february_output, &[20.0, 30.0]);
}

#[test]
fn test_single_output_value_creates_directory_for_all_results() {
    let directory = tempdir().expect("Failed to create temporary directory");
    let january = directory.path().join("january.nc");
    let february = directory.path().join("february.nc");
    let output_directory = directory.path().join("results");

    create_input(&january, [1.0, 3.0, 5.0, 7.0]);
    create_input(&february, [10.0, 20.0, 30.0, 40.0]);
    assert!(!output_directory.exists());

    let output = Command::new(env!("CARGO_BIN_EXE_ru_ne_vis"))
        .arg("--file")
        .arg(&january)
        .arg(&february)
        .args(["--mean", "temperature:time", "--output-netcdf"])
        .arg(&output_directory)
        .output()
        .expect("Failed to run RuNeVis");

    assert_success(&output);
    assert!(output_directory.is_dir());
    assert_mean_output(&output_directory.join("january_mean.nc"), &[3.0, 5.0]);
    assert_mean_output(&output_directory.join("february_mean.nc"), &[20.0, 30.0]);
}
