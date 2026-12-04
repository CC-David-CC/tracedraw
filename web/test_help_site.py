import unittest
from help_site import Page


class HostedHelpLinks(unittest.TestCase):
    def test_links_at_two_directory_depths(self):
        text = ("[browser](https://tracedraw.github.io/tracedraw/) "
                "[changes](https://github.com/tracedraw/tracedraw/blob/main/CHANGELOG.md) "
                "[license](https://opensource.org/license/mit)")
        for topic, target in [("welcome", "../CHANGELOG.txt"), ("welcome/whats-new", "../../CHANGELOG.txt")]:
            page = Page(topic, "fr", text, {}, {}, False, hosted=True)
            self.assertNotIn("tracedraw.github.io", page.body)
            self.assertIn('href="%s"' % target, page.body)
            self.assertIn('href="https://opensource.org/license/mit"', page.body)
        regular = Page("welcome", "en", text, {}, {}, False)
        self.assertIn('href="https://tracedraw.github.io/tracedraw/"', regular.body)
        self.assertIn('href="https://github.com/tracedraw/tracedraw/blob/main/CHANGELOG.md"', regular.body)
