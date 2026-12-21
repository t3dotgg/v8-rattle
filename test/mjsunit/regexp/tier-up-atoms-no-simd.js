// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --regexp-tier-up-atoms --no-regexp-simd
// Flags: --regexp-tier-up-atoms-ticks=2 --no-regexp-interpret-all

// Without vectors, plain patterns stay with the search in the runtime. With
// the flag g, the call that finds this out has space for many matches.

function assertHasNoCode(re) {
  assertEquals('ATOM', %RegexpTypeTag(re));
  assertFalse(%RegexpHasNativeCode(re, true));
  assertFalse(%RegexpHasNativeCode(re, false));
}

{
  const re = /a/g;
  for (let i = 0; i < 5; i++) {
    assertEquals('b-b-b', 'a-a-a'.replace(re, 'b'));
    assertEquals('--', 'a-a-a'.replace(re, ''));
    assertEquals('\u4e2d--', '\u4e2da-a-a'.replace(re, ''));
    assertEquals(['a', 'a', 'a'], 'a-a-a'.match(re));
    assertEquals(['', '-', '-', ''], 'a-a-a'.split(re));
  }
  assertHasNoCode(re);
}

{
  const re = /tion/;
  for (let i = 0; i < 5; i++) {
    assertEquals(6, re.exec('a question').index);
    assertFalse(re.test('an answer'));
    assertEquals('a ques!', 'a question'.replace(re, '!'));
  }
  assertHasNoCode(re);
}
