from django.http import JsonResponse
from pyo3_utils import double


def double_number(request, number):
    """View that doubles a number using PyO3 Rust function."""
    try:
        result = double(number)
        return JsonResponse({
            'input': number,
            'output': result
        })
    except ValueError as e:
        return JsonResponse({
            'error': str(e)
        }, status=400)
