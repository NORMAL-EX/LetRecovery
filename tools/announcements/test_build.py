# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
"""build.py 的测试：python -m unittest discover tools/announcements"""
import json
import tempfile
import unittest
from pathlib import Path

import build as announcements

ROOT = Path(__file__).resolve().parents[2]
NOW = 1_798_243_200  # 2026-12-26 00:00 UTC


class BuildTest(unittest.TestCase):
    def setUp(self):
        self._directory = tempfile.TemporaryDirectory()
        self.source = Path(self._directory.name)

    def tearDown(self):
        self._directory.cleanup()

    def write(self, name: str, text: str):
        (self.source / name).write_text(text, encoding="utf-8")

    def build(self):
        return announcements.build(self.source, NOW)

    def test_a_popup_with_translation_and_link(self):
        self.write("2026-12-25-a.md", "---\nkind: popup\nlevel: warning\ntitle: 标题\nstart: 2026-12-25\n"
                   "end: 2026-12-26\nlink: https://letrecovery.net\n---\n\n**正文**\n")
        self.write("2026-12-25-a.en-US.md", "---\ntitle: Title\nlink_text: Open\n---\nBody\n")
        feed, expired = self.build()
        self.assertEqual(expired, [])
        [entry] = feed["announcements"]
        self.assertEqual(entry["id"], "2026-12-25-a")
        self.assertEqual(entry["body"], "**正文**")
        self.assertEqual(entry["link"], {"text": "查看详情", "url": "https://letrecovery.net"})
        # 北京时间：12 月 25 日 0 点开始，到 26 日结束
        self.assertEqual(entry["starts_at"], 1_798_128_000)
        self.assertEqual(entry["ends_at"], 1_798_128_000 + 2 * 86_400)
        self.assertEqual(entry["translations"]["en-US"]["link_text"], "Open")

    def test_a_survey_says_what_it_collects(self):
        script = "```letscript\nstate a = 0\nrating(a)\nsubmit(\"提交\", {rating: a})\n```\n"
        self.write("s.md", "---\nkind: popup\ntitle: 调查\nform: rating 1-5; way 搜索|朋友; text 500\n"
                   "public: rating, way\n---\n" + script)
        [entry] = self.build()[0]["announcements"]
        self.assertEqual(entry["script"], 1)
        # 旧版软件会把脚本当成代码显示出来
        self.assertEqual(entry["min_version"], "1.0.0.1")
        self.assertEqual(entry["form"], {
            "fields": {
                "rating": {"type": "number", "min": 1, "max": 5},
                "way": {"type": "choice", "options": ["搜索", "朋友"]},
                "text": {"type": "text", "max": 500},
            },
            "public": ["rating", "way"],
        })

    def test_mistakes_in_a_survey_are_explained(self):
        script = "```letscript\nsubmit(\"提交\", {rating: 1})\n```\n"
        for settings, body, message in [
            ("", script, "要用 form 写明"),
            ("form: rating 1-5\n", "没有脚本", "没有 letscript 脚本"),
            ("form: rating 5-1\n", script, "范围不对"),
            ("form: rating\n", script, "后面要写"),
            ("form: 评分 1-5\n", script, "只能用小写字母"),
            ("form: way 搜索|搜索\n", script, "重复"),
            ("form: text 500\npublic: text\n", script, "不能公布"),
            ("form: rating 1-5\npublic: other\n", script, "不在 form 里"),
        ]:
            self.write("s.md", f"---\nkind: popup\ntitle: 调查\n{settings}---\n{body}")
            with self.assertRaises(announcements.AnnouncementError) as caught:
                self.build()
            self.assertIn(message, str(caught.exception))
        self.write("s.md", "---\nkind: tip\ntitle: 调查\nform: rating 1-5\n---\n" + script)
        with self.assertRaises(announcements.AnnouncementError) as caught:
            self.build()
        self.assertIn("弹窗", str(caught.exception))

    def test_code_that_only_shows_a_script_is_not_one(self):
        self.assertFalse(announcements.has_script("````\n```letscript\nx\n```\n````\n"))
        self.assertFalse(announcements.has_script("```json\n{}\n```\n"))
        self.assertTrue(announcements.has_script("```json\n{}\n```\n```LetScript\nx\n```\n"))

    def test_drafts_and_expired_announcements_are_not_published(self):
        self.write("_draft.md", "不是公告")
        self.write("README.md", "说明")
        self.write("old.md", "---\nkind: tip\ntitle: 旧的\nend: 2026-12-01\n---\n")
        self.write("new.md", "---\nkind: tip\ntitle: 新的\n---\n")
        feed, expired = self.build()
        self.assertEqual([e["id"] for e in feed["announcements"]], ["new"])
        self.assertEqual(expired, ["old"])

    def test_mistakes_are_reported(self):
        for text in [
            "没有设置",
            "---\nkind: tip\n",
            "---\nkind: banner\ntitle: x\n---\n",
            "---\nkind: tip\n---\n",
            "---\nkind: popup\ntitle: x\n---\n",
            "---\nkind: tip\ntitle: x\ncolour: red\n---\n",
            "---\nkind: tip\ntitle: x\nlink: file:///C:/a.exe\n---\n",
            "---\nkind: tip\ntitle: x\nstart: 2027-01-02\nend: 2027-01-01\n---\n",
            "---\nkind: tip\ntitle: x\nstart: 明天\n---\n",
        ]:
            with self.subTest(text=text):
                self.write("a.md", text)
                with self.assertRaises(announcements.AnnouncementError):
                    self.build()

    def test_a_translation_needs_its_original(self):
        self.write("a.en-US.md", "---\ntitle: x\n---\n")
        with self.assertRaises(announcements.AnnouncementError):
            self.build()

    def test_repository_sources_and_documented_example_match_the_schema(self):
        announcements.build(ROOT / "announcements", NOW)
        example = json.loads((ROOT / "docs/examples/announcements.json").read_text(encoding="utf-8"))
        self.assertEqual(example["schema_version"], announcements.SCHEMA_VERSION)
        for entry in example["announcements"]:
            self.assertIn(entry["kind"], announcements.KINDS)
            self.assertIn(entry["level"], announcements.LEVELS)


if __name__ == "__main__":
    unittest.main()
