// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// Flags: --allow-natives-syntax --turbofan
// Flags: --max-inlined-bytecode-size-cumulative=30
// Flags: --max-inlined-bytecode-size-small=10

// The same where the targets could be inlined, but not all of them fit into the
// budget.
d8.file.execute('test/mjsunit/compiler/polymorphic-dispatch.js');
