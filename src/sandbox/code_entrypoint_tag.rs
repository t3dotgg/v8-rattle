// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/code-entrypoint-tag.h

pub const kCodeEntrypointTagShift: i32 = 57;

pub const kCodeEntrypointTagMask: usize = 0x7f << kCodeEntrypointTagShift;

pub type CodeEntrypointTag = usize;
pub const kJSEntrypointTag: CodeEntrypointTag = 0;
pub const kWasmEntrypointTag: CodeEntrypointTag = 1 << kCodeEntrypointTagShift;
pub const kBytecodeHandlerEntrypointTag: CodeEntrypointTag = 2 << kCodeEntrypointTagShift;
pub const kLoadWithVectorICHandlerEntrypointTag: CodeEntrypointTag = 3 << kCodeEntrypointTagShift;
pub const kStoreWithVectorICHandlerEntrypointTag: CodeEntrypointTag = 4 << kCodeEntrypointTagShift;
pub const kStoreTransitionICHandlerEntrypointTag: CodeEntrypointTag = 5 << kCodeEntrypointTagShift;
pub const kRegExpEntrypointTag: CodeEntrypointTag = 6 << kCodeEntrypointTagShift;
pub const kCEntryEntrypointTag: CodeEntrypointTag = 7 << kCodeEntrypointTagShift;
pub const kCodeEntrypointTagForTesting: CodeEntrypointTag = 0x7c << kCodeEntrypointTagShift;
pub const kDisabledBuiltinEntrypointTag: CodeEntrypointTag = 0x7d << kCodeEntrypointTagShift;
pub const kInvalidEntrypointTag: CodeEntrypointTag = 0x7f << kCodeEntrypointTagShift;
