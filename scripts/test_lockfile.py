"""Regression checks for Hyperion's registry-only Cargo lock."""
import unittest

from lockfile import valid_sources


class RegistrySources(unittest.TestCase):
    def test_workspace_and_registry(self):
        roots = ''.join(
            f'[[package]]\nname = "{name}"\nversion = "0.1.0"\n'
            for name in ("hyperion-transport", "hyperion-photon-mc")
        )
        dep = '[[package]]\nname = "aequitas"\nversion = "0.12.0"\n'
        source = 'source = "registry+https://github.com/rust-lang/crates.io-index"\n'
        checksum = 'checksum = "' + "a" * 64 + '"\n'
        self.assertTrue(valid_sources(roots + dep + source + checksum))
        self.assertFalse(valid_sources(roots + dep + source + 'checksum = "xyz"\n'))
        self.assertFalse(valid_sources(roots + dep))
        self.assertFalse(valid_sources(roots + dep + source))
        self.assertFalse(valid_sources(roots + dep + 'source = "git+https://example.org/test"\n'))
        self.assertFalse(valid_sources(roots + roots))
        self.assertFalse(valid_sources("not a lockfile"))


if __name__ == "__main__":
    unittest.main()
