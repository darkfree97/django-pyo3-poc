use pyo3::prelude::*;
use pyo3::exceptions::PyValueError;

#[pyfunction]
fn double(n: i64) -> PyResult<i64> {
    if n > i64::MAX / 2 || n < i64::MIN / 2 {
        return Err(PyValueError::new_err("Number is too large to double without overflow"));
    }
    Ok(n * 2)
}

#[pymodule]
fn pyo3_utils(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(double, m)?)?;
    Ok(())
}
