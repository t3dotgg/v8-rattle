// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --regexp-tier-up-atoms
// Flags: --regexp-tier-up-atoms-ticks=20 --no-regexp-interpret-all

// Plain patterns are searched for by the runtime first, and get native code
// once they are used often.

const kOneByte = true;
const kTwoByte = false;

// Only processors with the right vectors do this. On all others, nothing here
// gets code, and all results have to be the same.
const tiersUp = (() => {
  const re = /probe/;
  for (let i = 0; i < 50; i++) assertFalse(re.test('a subject'));
  return %RegexpHasNativeCode(re, kOneByte);
})();

function assertHasCode(re, one_byte, two_byte) {
  assertEquals('ATOM', %RegexpTypeTag(re));
  assertEquals(tiersUp && one_byte, %RegexpHasNativeCode(re, kOneByte));
  assertEquals(tiersUp && two_byte, %RegexpHasNativeCode(re, kTwoByte));
}

// Each encoding of the subject has its own code.
{
  const re = /tion/;
  const once = () => {
    const m = re.exec('a question');
    assertEquals(['tion', 6, 'a question'], [m[0], m.index, m.input]);
    assertEquals('a ques', RegExp.leftContext);
    assertNull(re.exec('an answer'));
    assertEquals(4, 'relation'.search(re));
  };
  once();
  assertHasCode(re, false, false);
  for (let i = 0; i < 20; i++) once();
  assertHasCode(re, true, false);
  for (let i = 0; i < 3; i++) {
    assertEquals(8, re.exec('\u4e2d a question').index);
    assertFalse(re.test('\u4e2d tio'));
    assertHasCode(re, true, true);
    once();
  }
}

// A long subject counts for more.
{
  const re = /needle/;
  assertFalse(re.test('hay '.repeat(200)));
  assertHasCode(re, false, false);
  assertTrue(re.test('hay '.repeat(200) + 'needle'));
  assertHasCode(re, true, false);
  assertEquals(800, re.exec('hay '.repeat(200) + 'needle').index);
}

// All literals with the same source and flags share the code.
{
  const make = () => new RegExp('shared', 'g');
  for (let i = 0; i < 30; i++) assertTrue(make().test('is shared'));
  assertHasCode(make(), true, false);
  assertHasCode(new RegExp('shared', ''), false, false);
}

// Global and sticky use, and what the results are made of.
{
  const comma = /,/g;
  const word = /!x/gu;
  for (let i = 0; i < 30; i++) {
    assertEquals('a;b;;c', 'a,b,,c'.replace(comma, ';'));
    assertEquals('abc', 'a,b,,c'.replace(comma, ''));
    assertEquals('a<1>b<3>c', 'a,b,c'.replace(comma, (m, at) => `<${at}>`));
    assertEquals([',', ','], 'a,b,c'.match(comma));
    assertEquals(['a', 'b', '', 'c'], 'a,b,,c'.split(comma));
    assertEquals([1, 3], [...'a,b,c'.matchAll(comma)].map(m => m.index));
    comma.lastIndex = 2;
    assertTrue(comma.test('a,b,c'));
    assertEquals(4, comma.lastIndex);
    assertFalse(comma.test('a,b,c'));
    assertEquals(0, comma.lastIndex);
    word.lastIndex = 2;  // In the middle of the character.
    assertEquals(3, word.exec('a\u{1f600}!x').index);
    word.lastIndex = 0;
  }
  assertHasCode(comma, true, false);
  assertHasCode(word, false, true);
}

// Long patterns don't get code.
{
  const re = new RegExp('0123456789abcdefghijklmnopqrstuvwxyz'.repeat(3));
  for (let i = 0; i < 50; i++) assertTrue(re.test('-' + re.source));
  assertHasCode(re, false, false);
}

// The search needs no space on the stack, so there is no exception if the
// compiler can't have it. With the flag g, it finds all matches in one call.
{
  const re = /stack/;
  const semicolon = /;/g;
  let calls = 0;
  function deep() {
    let frames;
    try {
      frames = deep();
    } catch (e) {
      assertInstanceof(e, RangeError);
      return 0;
    }
    if (frames >= 10 && frames < 60) {
      calls++;
      assertTrue(re.test('a stack'));
      assertFalse(re.test('a heap'));
      assertEquals('abcd', 'a;b;c;d'.replace(semicolon, ''));
    }
    return frames + 1;
  }
  deep();
  assertTrue(calls > 0);
  for (let i = 0; i < 30; i++) {
    assertTrue(re.test('a stack'));
    assertEquals('abcd', 'a;b;c;d'.replace(semicolon, ''));
  }
  assertHasCode(re, true, false);
  assertHasCode(semicolon, true, false);
}
