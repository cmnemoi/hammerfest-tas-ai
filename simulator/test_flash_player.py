import os

from flash_player import is_up_to_date


def test_the_driver_is_built_again_when_its_source_changes(tmp_path):
    source, driver = tmp_path / "driver.c", tmp_path / "driver.so"
    source.touch()
    assert not is_up_to_date(driver, source)

    driver.touch()
    assert is_up_to_date(driver, source)

    one_second_later = driver.stat().st_mtime + 1
    os.utime(source, (one_second_later, one_second_later))
    assert not is_up_to_date(driver, source)
