// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/code-sandboxing-mode.h

// Sandboxing mode of a unit of code.
//
// Hardware support allows code to run in a sandboxed execution mode. This enum
// is used to specify the sandboxing mode that a given unit of code executes in.
pub type CodeSandboxingMode = u8;
pub mod code_sandboxing_mode {
    pub const kSandboxed: u8 = 0;
    pub const kUnsandboxed: u8 = 1;
}
