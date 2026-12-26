import unittest

from backup import fit


def table(columns, rows, key=(0,)):
    return {"key": list(key), "columns": [[c, "U64"] for c in columns], "rows": rows}


class Fit(unittest.TestCase):
    def test_dropped_columns_are_left_out_of_every_row(self):
        old = table(["id", "usdt", "gold", "bio"], [[1, 0, 50, None], [2, 0, 70, None]])
        new, gone = fit(old, ["id", "gold"])
        self.assertEqual(gone, ["usdt", "bio"])
        self.assertEqual(new["rows"], [[1, 50], [2, 70]])
        self.assertEqual([c for c, _ in new["columns"]], ["id", "gold"])
        self.assertEqual(new["key"], [0])

    def test_the_key_follows_its_column_when_columns_before_it_go(self):
        old = table(["capital_id", "mob_id", "hp"], [[0, 9, 30]], key=(1,))
        new, _ = fit(old, ["mob_id", "hp"])
        self.assertEqual((new["key"], new["rows"]), ([0], [[9, 30]]))

    def test_same_columns_or_new_columns_leave_the_table_alone(self):
        old = table(["id", "gold"], [[1, 50]])
        self.assertEqual(fit(old, ["id", "gold"]), (old, []))
        self.assertEqual(fit(old, ["id", "gold", "level"]), (old, []))


if __name__ == "__main__":
    unittest.main()
