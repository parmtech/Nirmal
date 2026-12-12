# SPDX-License-Identifier: Apache-2.0
"""Exercise the reader against a real volume written by the K5.1 shell."""
import os
import subprocess
import sys
import tempfile
from pathlib import Path

from console_test import boot, bye, ok, out, old, new
from volume_init import initialize

names = ["ਕੰਮ", "ਨੋਟ", "ਕੰਮ/ਚਿੱਠੀ", "ਖਾਲੀ", "A  B"]
sample = out / "reader-demo.img"
reader = Path("compiler/target/release/examples/nirmal-reader")
listing = 'ਫੋਲਡਰ  "ਕੰਮ/"\n1  "ਨੋਟ"\n2  "ਕੰਮ/ਚਿੱਠੀ"\n3  "ਖਾਲੀ"\n4  "A  B"'
which = listing + "\nਕਿਹੜੀ ਫ਼ਾਈਲ? ਨੰਬਰ ਜਾਂ ਦੋਹਰੇ ਹਵਾਲਾ ਚਿੰਨ੍ਹਾਂ ਵਿੱਚ ਨਾਂ ਲਿਖੋ।"
unknown = "ਗੱਲ ਸਾਫ਼ ਨਹੀਂ ਹੋਈ। ਫ਼ਾਈਲਾਂ ਵਿਖਾਉਣ ਜਾਂ ਪੜ੍ਹਨ ਲਈ ਕਹੋ।"
note = f'"ਨੋਟ" → "{old}"'
letter = f'"ਕੰਮ/ਚਿੱਠੀ" → "{new}"'
ask_note = '"ਨੋਟ" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ।'
ask_letter = '"ਕੰਮ/ਚਿੱਠੀ" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ।'
empty_memory = "ਮੈਨੂੰ ਕੋਈ ਪੜ੍ਹੀ ਹੋਈ ਫ਼ਾਈਲ ਯਾਦ ਨਹੀਂ।"
no_earlier = "ਇਸ ਤੋਂ ਪਹਿਲਾਂ ਦੀ ਕੋਈ ਫ਼ਾਈਲ ਯਾਦ ਨਹੀਂ।"
ask_empty = '"ਖਾਲੀ" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ।'
ask_spaces = '"A  B" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ।'
cancelled = "ਠੀਕ ਏ, ਫ਼ਾਈਲ ਨਹੀਂ ਪੜ੍ਹੀ।"
reset = "ਪਿਛਲੀ ਗੱਲ ਭੁੱਲ ਗਈ ਹਾਂ।"


def history(*slots):
    rows = ["ਪੜ੍ਹੀਆਂ ਫ਼ਾਈਲਾਂ (ਆਖ਼ਰੀ ਵਾਰ ਪੜ੍ਹੀ ਫ਼ਾਈਲ ਸਭ ਤੋਂ ਉੱਪਰ)"]
    rows.extend(f'{n}  "{names[i]}"' for n, i in enumerate(slots, start=1))
    return "\n".join(rows)


turns = [
    ("ਮੈਨੂੰ ਸਾਰੀਆਂ ਫ਼ਾਈਲਾਂ ਵਿਖਾ ਦੇ", listing),
    ('ਫਾਈਲ "ਨੋਟ" ਪੜ੍ਹੋ', note),
    ('file "ਕੰਮ/ਚਿੱਠੀ" open kar de', letter),
    ("ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ", ask_note),
    ("ਨਹੀਂ", "ਠੀਕ ਏ, ਫ਼ਾਈਲ ਨਹੀਂ ਪੜ੍ਹੀ।"),
    ("ਹਾਂ", unknown),
    ("ਏਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", ask_letter),
    ("ਹਾਂ ਜੀ", letter),
    ("ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ", ask_note),
    ("haan", note),
    ("ਸੰਦਰਭ ਭੁੱਲ ਜਾਓ", "ਪਿਛਲੀ ਗੱਲ ਭੁੱਲ ਗਈ ਹਾਂ।"),
    ("ਉਹਦੇ ਅੰਦਰ ਕੀ ਲਿਖਿਆ ਏ?", which),
    ("ਦੂਜੀ ਵਾਲੀ", ask_letter),
    ("ہاں", letter),
    ('ਫਾਈਲ "ਨੋਟ" ਦੇ ਅੰਦਰ ਕੀ ਲਿਖਿਆ ਏ?', ask_note),
    ("files dikhao", listing),
    ("ਹਾਂ", unknown),
    ('"ਨੋਟ" ਨਾ ਮਿਟਾਈਂ', "ਕੁਝ ਵੀ ਨਹੀਂ ਮਿਟਾਇਆ।"),
    ('ਮਿਟਾਓ "ਨੋਟ"', unknown),
    ('"ਕੰਮ" ਖੋਲ੍ਹੋ', "ਇਹ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।"),
    ('"A B" ਵਿਖਾ', "ਇਹ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।"),
    ('"A  B" ਪੜ੍ਹ ਕੇ ਵਿਖਾ', '"A  B" → "ਮਿਟਾ ਦੇ"'),
    ('فائل "ਖਾਲੀ" پڑھو', '"ਖਾਲੀ" → ""'),
    ('"ਨੋਟ" ਖੋਲ੍ਹੋ', note),
    # Four visits after the last reset. The folder never appears here.
    ("ਪਹਿਲਾਂ ਕਿਹੜੀਆਂ ਫ਼ਾਈਲਾਂ ਪੜ੍ਹੀਆਂ ਸੀ?", history(1, 3, 4, 2)),
    ("ਦੂਜੀ ਵਾਲੀ", ask_empty),
    ("ਨਹੀਂ, ਉਹ ਨਹੀਂ, ਪਹਿਲੀ ਵਾਲੀ", ask_note),
    ("ਹਾਂ ਜੀ", note),
    ("ਹਿਸਟਰੀ ਵਿਖਾ", history(1, 3, 4, 2)),
    ("੩", ask_spaces),
    ("ਉਸ ਤੋਂ ਵੀ ਪਹਿਲਾਂ ਵਾਲੀ", ask_letter),
    ("ਹਾਂ", letter),
    ("ਉਸ ਤੋਂ ਪਹਿਲਾਂ ਵਾਲੀ ਵਿਖਾ", ask_note),
    ("ਨਹੀਂ, ਉਸ ਤੋਂ ਵੀ ਪਹਿਲਾਂ ਵਾਲੀ", ask_empty),
    ("ਨਹੀਂ", cancelled),
    ("ਹਾਂ", unknown),
    ("ਪਿਛਲੀ ਤੋਂ ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ", ask_empty),
    ("ਉਸ ਤੋਂ ਵੀ ਪਹਿਲਾਂ ਵਾਲੀ", ask_spaces),
    ("ਉਸ ਤੋਂ ਵੀ ਪਹਿਲਾਂ ਵਾਲੀ", ask_letter),
    ("ਉਸ ਤੋਂ ਵੀ ਪਹਿਲਾਂ ਵਾਲੀ", no_earlier),
    ("ਹਾਂ", unknown),
    ("history vikha", history(2, 1, 3, 4, 2)),
    ("ਆਖ਼ਰੀ ਵਾਲੀ", ask_letter),
    ("ਨਹੀਂ, ਉਹ ਨਹੀਂ, ਪਹਿਲੀ ਵਾਲੀ", unknown),  # 1 and 5 are the same file
    ("ਹਾਂ", unknown),
    ("ਮੈਂ ਪਹਿਲਾਂ ਕਿਹੜੀਆਂ ਫ਼ਾਈਲਾਂ ਪੜ੍ਹੀਆਂ ਸੀ?", history(2, 1, 3, 4, 2)),
    ("ਦੂਜੀ ਵਾਲੀ", ask_note),
    ("ਦੂਜੀ ਨਹੀਂ, ਤੀਜੀ ਵਾਲੀ", ask_empty),
    ("نہیں، پہلی والی", ask_letter),
    ("ہاں", letter),
    ("मैनूं सारियां फाइलां विखा दे", listing),
    ("२", ask_letter),
    ("नहीं, पहली वाली", ask_note),
    ("हाँ जी", note),
    ("ਜਿਹੜੀ ਹੁਣੇ ਪੜ੍ਹੀ ਸੀ, ਉਹ ਫੇਰ ਵਿਖਾ", ask_note),
    ("ਸਭ ਭੁੱਲ ਜਾ", reset),
    ("ਹਾਂ", unknown),
    ("ਪਹਿਲਾਂ ਮੈਂ ਕਿਹੜੀਆਂ ਕਿਹੜੀਆਂ ਫ਼ਾਈਲਾਂ ਪੜ੍ਹੀਆਂ ਸੀ?", empty_memory),
    ("ਫੇਰ ਵਿਖਾ", no_earlier),
    ("ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ", listing),
    ("ਆਖ਼ਰੀ ਵਾਲੀ", ask_spaces),
    ("ਨਹੀਂ, ਉਹ ਨਹੀਂ, ਪਹਿਲੀ ਵਾਲੀ", ask_note),
    ("ਹਾਂ", note),
    ("दूजी वाली विखा", ask_letter),
    ("ਇਹਦੇ ਅੰਦਰ ਕੀ ਆ?", ask_letter),
    ("ਹਾਂ ਜੀ, ਪਰ ਰੁਕੋ", unknown),
    ("ਹਾਂ", unknown),
    ("ਓਹੀ ਫੇਰ ਵਿਖਾ", ask_note),
    ("ਨਹੀਂ ਉਸ ਤੋਂ ਪਹਿਲਾਂ ਵਾਲੀ ਖੋਲ੍ਹ ਦੇ", unknown),
    ("ਹਾਂ", unknown),
    ("میں کیہڑیاں فائلاں پڑھیاں سی؟", history(1)),
    ("/reset", reset),
    # Explicit text searches scan all visible files, not folders. Only the
    # confirmed result becomes a visit. Quoted search data is never a command.
    ('ਲਿਖਤ ਵਿੱਚ "ਪੰਜਾਬੀ" ਲੱਭੋ', 'ਲਿਖਤ ਮਿਲੀ (ਫ਼ਾਈਲਾਂ):\n1  "ਕੰਮ/ਚਿੱਠੀ"'),
    ("ਹਿਸਟਰੀ ਵਿਖਾਓ", empty_memory),
    ('find "ਸਤਿ" in files', 'ਲਿਖਤ ਮਿਲੀ (ਫ਼ਾਈਲਾਂ):\n1  "ਨੋਟ"'),
    ("ਪਹਿਲੀ ਵਾਲੀ", ask_note),
    ("ਹਾਂ", note),
    ('فائلاں وچ "ਮਿਟਾ ਦੇ" لبھ دے', 'ਲਿਖਤ ਮਿਲੀ (ਫ਼ਾਈਲਾਂ):\n1  "A  B"'),
    ("1", ask_spaces),
    ("ਨਹੀਂ", cancelled),
    ("ਹਾਂ", unknown),
    ('फाइलां विच "ਪੰਜਾਬੀ" लब्भ दे', 'ਲਿਖਤ ਮਿਲੀ (ਫ਼ਾਈਲਾਂ):\n1  "ਕੰਮ/ਚਿੱਠੀ"'),
    ("1", ask_letter),
    ("ਹਾਂ", letter),
    ("ਹਿਸਟਰੀ ਵਿਖਾਓ", history(2, 1)),
    ('find "unmatched" in files', "ਇਸ ਲਿਖਤ ਵਾਲੀ ਕੋਈ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।"),
    ("1", unknown),
    ('find "ਪੰਜਾਬੀ" in files ਤੇ ਮਿਟਾ ਦੇ', unknown),
    ("ਹਾਂ", unknown),
    ("/reset", reset),
    ('ਅਰਥ ਤੋਂ "hello" ਲੱਭੋ', 'ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਸਬੰਧਤ ਫ਼ਾਈਲਾਂ:\n1  "ਨੋਟ"'),
    ("ਹਿਸਟਰੀ ਵਿਖਾਓ", empty_memory),
    ('find "hello" in files', "ਇਸ ਲਿਖਤ ਵਾਲੀ ਕੋਈ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।"),
    ('find related "punjabi" in files', 'ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਸਬੰਧਤ ਫ਼ਾਈਲਾਂ:\n1  "ਕੰਮ/ਚਿੱਠੀ"'),
    ("1", ask_letter),
    ("ਹਾਂ", letter),
    ('معنی توں "ਸਲਾਮ" لبھ دے', 'ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਸਬੰਧਤ ਫ਼ਾਈਲਾਂ:\n1  "ਨੋਟ"'),
    ("1", ask_note),
    ("ਨਹੀਂ", cancelled),
    ("ਹਾਂ", unknown),
    ('अर्थ नाल "cup" लब्भ दे', "ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਕੋਈ ਸਬੰਧਤ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।"),
    ('find related "hello" in files ਤੇ ਮਿਟਾ ਦੇ', unknown),
    ("ਹਿਸਟਰੀ ਵਿਖਾਓ", history(2)),
    ("/reset", reset),
    ('ਅਰਥ ਤੋਂ "hello" ਜਾਂ "punjabi" ਲੱਭੋ', 'ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਸਬੰਧਤ ਫ਼ਾਈਲਾਂ:\n1  "ਨੋਟ"\n2  "ਕੰਮ/ਚਿੱਠੀ"'),
    ("ਦੂਜੀ ਵਾਲੀ", ask_letter),
    ('ਅਰਥ ਤੋਂ "ਹਾਰ" ਲੱਭੋ', '"ਹਾਰ" ਦਾ ਕਿਹੜਾ ਅਰਥ? "ਗਲ ਦਾ ਹਾਰ" ਜਾਂ "ਹਾਰ ਜਾਣਾ"। ਸਿਰਫ਼ ਸਹੀ ਅਰਥ ਦੱਸੋ।'),
    ("ਹਾਂ", unknown),
    ("1", unknown),
    ('find related "hello" and "punjabi" in files', "ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਕੋਈ ਸਬੰਧਤ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।"),
    ('find related "hello" and "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ" in files', 'ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਸਬੰਧਤ ਫ਼ਾਈਲਾਂ:\n1  "ਨੋਟ"'),
    ("1", ask_note),
    ("ਹਾਂ", note),
    ('معنی توں "پنجابی" یا "bank" لبھ دے', '"bank" ਦਾ ਕਿਹੜਾ ਅਰਥ? "ਵਿੱਤੀ ਬੈਂਕ" ਜਾਂ "ਦਰਿਆ ਦਾ ਕੰਢਾ"। ਸਿਰਫ਼ ਸਹੀ ਅਰਥ ਦੱਸੋ।'),
    ('ਅਰਥ ਤੋਂ "ਦਰਿਆ ਦਾ ਕੰਢਾ" ਲੱਭੋ', "ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਕੋਈ ਸਬੰਧਤ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।"),
    ('अर्थ नाल "कल" लब्भ दे', '"कल" ਦਾ ਕਿਹੜਾ ਅਰਥ? "ਬੀਤਿਆ ਕੱਲ੍ਹ" ਜਾਂ "ਆਉਣ ਵਾਲਾ ਕੱਲ੍ਹ"। ਸਿਰਫ਼ ਸਹੀ ਅਰਥ ਦੱਸੋ।'),
    ("ਹਿਸਟਰੀ ਵਿਖਾਓ", history(1)),
    ("/reset", reset),
    ('ਅਰਥ ਤੋਂ "ਪੰਜਾਬੀ" ਜਾਂ "ਹਾਰ" ਲੱਭੋ', '"ਹਾਰ" ਦਾ ਕਿਹੜਾ ਅਰਥ? "ਗਲ ਦਾ ਹਾਰ" ਜਾਂ "ਹਾਰ ਜਾਣਾ"। ਸਿਰਫ਼ ਸਹੀ ਅਰਥ ਦੱਸੋ।'),
    ("ਗਲ ਵਾਲਾ", 'ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਸਬੰਧਤ ਫ਼ਾਈਲਾਂ:\n1  "ਕੰਮ/ਚਿੱਠੀ"'),
    ("1", ask_letter),
    ("ਹਾਂ", letter),
    ('find related "bank" and "ਕੱਲ੍ਹ" in files', '"bank" ਦਾ ਕਿਹੜਾ ਅਰਥ? "ਵਿੱਤੀ ਬੈਂਕ" ਜਾਂ "ਦਰਿਆ ਦਾ ਕੰਢਾ"। ਸਿਰਫ਼ ਸਹੀ ਅਰਥ ਦੱਸੋ।'),
    ("ਪੈਸਿਆਂ ਵਾਲਾ", '"ਕੱਲ੍ਹ" ਦਾ ਕਿਹੜਾ ਅਰਥ? "ਬੀਤਿਆ ਕੱਲ੍ਹ" ਜਾਂ "ਆਉਣ ਵਾਲਾ ਕੱਲ੍ਹ"। ਸਿਰਫ਼ ਸਹੀ ਅਰਥ ਦੱਸੋ।'),
    ("آنے والا", "ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਕੋਈ ਸਬੰਧਤ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।"),
    ("ਹਿਸਟਰੀ ਵਿਖਾਓ", history(2)),
    ('ਅਰਥ ਤੋਂ "ਹਾਰ" ਲੱਭੋ', '"ਹਾਰ" ਦਾ ਕਿਹੜਾ ਅਰਥ? "ਗਲ ਦਾ ਹਾਰ" ਜਾਂ "ਹਾਰ ਜਾਣਾ"। ਸਿਰਫ਼ ਸਹੀ ਅਰਥ ਦੱਸੋ।'),
    ("ਹਾਂ", unknown),
    ("ਗਲ ਵਾਲਾ", unknown),
    ('ਅਰਥ ਤੋਂ "bank" ਲੱਭੋ', '"bank" ਦਾ ਕਿਹੜਾ ਅਰਥ? "ਵਿੱਤੀ ਬੈਂਕ" ਜਾਂ "ਦਰਿਆ ਦਾ ਕੰਢਾ"। ਸਿਰਫ਼ ਸਹੀ ਅਰਥ ਦੱਸੋ।'),
    ("/reset", reset),
    ("paise wala", unknown),
    ('ਅਰਥ ਤੋਂ "hello" ਜਾਂ "punjabi" ਲੱਭੋ', 'ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਸਬੰਧਤ ਫ਼ਾਈਲਾਂ:\n1  "ਨੋਟ"\n2  "ਕੰਮ/ਚਿੱਠੀ"'),
    ("ਹੁਣ hello ਦੀ ਥਾਂ ਪਾਣੀ", 'ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਸਬੰਧਤ ਫ਼ਾਈਲਾਂ:\n1  "ਕੰਮ/ਚਿੱਠੀ"'),
    ("ਪਹਿਲੀ ਵਾਲੀ", ask_letter),
    ("ਹਾਂ", letter),
    ("ਉਹੀ ਫੇਰ ਲੱਭੋ", 'ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਸਬੰਧਤ ਫ਼ਾਈਲਾਂ:\n1  "ਕੰਮ/ਚਿੱਠੀ"'),
    ('replace search "punjabi" with "ਸਲਾਮ"', 'ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਸਬੰਧਤ ਫ਼ਾਈਲਾਂ:\n1  "ਨੋਟ"'),
    ("ਹੁਣ ਸਲਾਮ ਦੀ ਥਾਂ ਹਾਰ", '"ਹਾਰ" ਦਾ ਕਿਹੜਾ ਅਰਥ? "ਗਲ ਦਾ ਹਾਰ" ਜਾਂ "ਹਾਰ ਜਾਣਾ"। ਸਿਰਫ਼ ਸਹੀ ਅਰਥ ਦੱਸੋ।'),
    ("ਗਲ ਵਾਲਾ", "ਸ਼ਬਦਕੋਸ਼ ਅਨੁਸਾਰ ਕੋਈ ਸਬੰਧਤ ਫ਼ਾਈਲ ਨਹੀਂ ਮਿਲੀ।"),
    ('find "ਪੰਜਾਬੀ" in files', 'ਲਿਖਤ ਮਿਲੀ (ਫ਼ਾਈਲਾਂ):\n1  "ਕੰਮ/ਚਿੱਠੀ"'),
    ('replace search "ਪੰਜਾਬੀ" with "ਸਤਿ"', 'ਲਿਖਤ ਮਿਲੀ (ਫ਼ਾਈਲਾਂ):\n1  "ਨੋਟ"'),
    ("repeat search", 'ਲਿਖਤ ਮਿਲੀ (ਫ਼ਾਈਲਾਂ):\n1  "ਨੋਟ"'),
    ("ਹਿਸਟਰੀ ਵਿਖਾਓ", history(2)),
    ("/reset", reset),
    ("repeat search", unknown),
]


def protocol(opt, disk):
    count = "".join(f"{'D' if i == 0 else 'F'}{i:02}:{name.encode().hex()}\n"
                    for i, name in enumerate(names)) + "END\n"
    text = "T:" + old.encode().hex() + "\n"
    malformed = ["", "N01x", "D01d", "W04A  Bx", "C04A  Bz", "M04A  Bz", "H ", "Z0", "H0", "ZZ", "R", "R0", "R00", "R05", "R16", "R-1", "R001", "R01 ", "Qx", "L ",
                 "R01" + " "*256, b"R01\0", b"R0X\x081", b"R01\x7f", b"R01\xff",
                 'rm "ਨੋਟ"', 'write "ਨੋਟ" "x"', 'run "greet"']
    # The first two distinct indices are 01, 03. Repeating 03 does not
    # advance the ring. Invalid requests must leave both entries intact.
    commands = [
        ("H", "H:\n"), ("L", count), ("S01", text), ("S03", "T:\n"), ("S00", "ERR\n"), ("S16", "ERR\n"), ("H", "H:\n"), ("R01", text), ("R03", "T:\n"), ("R03", "T:\n"),
        ("H", "H:0301\n"), *((line, "ERR\n") for line in malformed),
        ("L", count), ("H", "H:0301\n"), ("R01", text), ("H", "H:010301\n"),
        ("Z", "OK\n"), ("H", "H:\n"),
    ]
    for _ in range(9):
        commands.extend([("R01", text), ("R03", "T:\n")])
    commands.extend([("H", "H:" + "0301"*8 + "\n"), ("Z", "OK\n"), ("H", "H:\n"), ("Q", "")])
    boot(opt, "reader-wire", disk, commands, 0, 0, reader=True)


def launch(opt, disk, refused=False):
    args = [reader, "--opt", opt, "--disk", disk]
    if os.getenv("GITHUB_ACTIONS") and opt == "O2":
        # Exercise the actual artifact layout, including the default image.
        args = [Path("results/nirmal-reader")]
        if refused:
            args.extend(["--disk", disk])
    source = "".join(line + "\n" for line, _ in turns) + '/quit\n"ਨੋਟ" ਪੜ੍ਹੋ\n'
    result = subprocess.run(args, input=source.encode(), capture_output=True, timeout=30)
    if refused:
        if result.returncode != 1 or result.stdout or b"NIRMAL_VOLUME_REJECTED" not in result.stderr:
            raise ValueError(f"expected volume rejection, got {result.returncode} {result.stderr!r}")
        return
    expected = "".join(reply + "\n" for _, reply in turns).encode()
    (out / f"dialogue-{opt}.input").write_text(source, encoding="utf-8")
    (out / f"dialogue-{opt}.txt").write_bytes(result.stdout)
    (out / f"dialogue-{opt}.expected").write_bytes(expected)
    if result.returncode or result.stderr or result.stdout != expected:
        print(result.stdout.decode(errors="replace"), flush=True)
        raise ValueError(f"reader {opt} exit {result.returncode}, stderr {result.stderr!r}")
    if opt == "O2" and result.stdout != (out / "dialogue-O0.txt").read_bytes():
        raise ValueError("reader output differs between O0 and O2")


def test(opt):
    with tempfile.TemporaryDirectory() as tmp:
        disk = Path(tmp) / "fixture,copy.img"
        initialize(disk)
        boot(opt, "reader-seed", disk, [
            ('ਫੋਲਡਰ ਬਣਾਓ "ਕੰਮ"', ok),
            ('ਬਣਾਓ "ਨੋਟ"', ok), (f'ਲਿਖੋ "ਨੋਟ" "{old}"', ok),
            ('ਬਣਾਓ "ਕੰਮ/ਚਿੱਠੀ"', ok), (f'ਲਿਖੋ "ਕੰਮ/ਚਿੱਠੀ" "{new}"', ok),
            ('ਬਣਾਓ "ਖਾਲੀ"', ok), ('ਬਣਾਓ "A  B"', ok),
            ('ਲਿਖੋ "A  B" "ਮਿਟਾ ਦੇ"', ok), ("exit", bye)
        ], 8, 0)
        snapshot = disk.read_bytes()
        if opt == "O0":
            sample.write_bytes(snapshot)
        elif sample.read_bytes() != snapshot:
            raise ValueError("demo volumes differ")
        protocol(opt, disk)
        if disk.read_bytes() != snapshot:
            raise ValueError("raw protocol changed disk")
        launch(opt, disk)
        if disk.read_bytes() != snapshot or sample.read_bytes() != snapshot:
            raise ValueError("reader changed input")
        disk.write_bytes(bytes(1 << 20))
        launch(opt, disk, refused=True)
        if disk.read_bytes() != bytes(1 << 20):
            raise ValueError("unmarked disk changed")
    evidence = (f"{opt} reader V3 passed 4 boots and {len(turns)} dialogue turns, "
                "16-entry guest history, exact and compound dictionary search, ambiguity without scans, corrections and reset verified, "
                "unmarked disk refused, volumes byte-identical")
    (out / f"reader-{opt}.log").write_text(evidence + "\n", encoding="utf-8")
    print(evidence, flush=True)


if __name__ == "__main__":
    test(sys.argv[1])
