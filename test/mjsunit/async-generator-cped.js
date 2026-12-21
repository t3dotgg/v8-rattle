// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax

// An async generator that goes on behind a `yield` in a microtask, because the
// next request waits already, has the continuation preserved embedder data
// from before the `yield`, whatever it has yielded.

const {
  getContinuationPreservedEmbedderData,
  setContinuationPreservedEmbedderData,
} = d8.getExtrasBindingObject();

class Class {}
const dictionary = {};
for (let i = 0; i < 2000; i++) dictionary['p' + i] = i;

const values = [
  undefined, null, 1, 1.5, 'text', Symbol(), 1n, {}, {a: 1}, [], [1], new Class,
  () => {}, /a/, new Map, new Date(0), Object.create(null), dictionary,
  new Proxy({}, {}), Promise.resolve(1), {then(resolve) { resolve(1); }},
  {then: 1},
];

let steps = 0;
async function* generator(value, data) {
  try {
    yield value;
    assertEquals(data, getContinuationPreservedEmbedderData());
    steps++;
    await value;
    assertEquals(data, getContinuationPreservedEmbedderData());
    steps++;
    yield value;
    steps++;
  } finally {
    assertEquals(data, getContinuationPreservedEmbedderData());
    steps++;
  }
}

for (const value of values) {
  for (const data of [undefined, 1, {}, 'data']) {
    setContinuationPreservedEmbedderData(data);
    const requests = generator(value, data);
    const results = [];
    for (const result of [requests.next(), requests.next(), requests.next()]) {
      result.then(({done}) => results.push(done), (e) => results.push(e));
    }
    setContinuationPreservedEmbedderData('another');
    steps = 0;
    %PerformMicrotaskCheckpoint();
    assertEquals([false, false, true], results);
    assertEquals(4, steps);
  }
}

// The same for requests that throw or return.
async function* caught(data) {
  try {
    yield [1];
  } catch (e) {
    assertEquals('thrown', e);
    assertEquals(data, getContinuationPreservedEmbedderData());
    steps++;
  }
  try {
    yield [2];
  } finally {
    assertEquals(data, getContinuationPreservedEmbedderData());
    steps++;
  }
}
{
  setContinuationPreservedEmbedderData('data');
  const requests = caught('data');
  requests.next();
  requests.throw('thrown');
  requests.return([3]);
  setContinuationPreservedEmbedderData('another');
  steps = 0;
  %PerformMicrotaskCheckpoint();
  assertEquals(2, steps);
}
