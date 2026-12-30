import tempfile
import unittest
from pathlib import Path

from check_file_size import MAX_LINES, oversized


class CheckFileSizeTest(unittest.TestCase):
    def test_flags_only_long_source_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            long_rs = Path(tmp, "long.rs")
            long_rs.write_text("x\n" * (MAX_LINES + 1))
            short_rs = Path(tmp, "short.rs")
            short_rs.write_text("x\n" * MAX_LINES)
            long_md = Path(tmp, "notes.md")
            long_md.write_text("x\n" * (MAX_LINES + 50))
            self.assertEqual(oversized([long_rs, short_rs, long_md]), [(long_rs, MAX_LINES + 1)])


if __name__ == "__main__":
    unittest.main()
