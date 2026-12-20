// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// What programs have that run before the builtins are there: mksnapshot, which makes them, and those that make its source. All others have the file
// that mksnapshot writes in this place.
    .section .rodata
    .balign 64
    .globl v8_Default_embedded_blob_code_, v8_Default_embedded_blob_code_size_, v8_Default_embedded_blob_data_, v8_Default_embedded_blob_data_size_
v8_Default_embedded_blob_code_size_: .long 0
v8_Default_embedded_blob_data_size_: .long 0
v8_Default_embedded_blob_code_: .byte 0
v8_Default_embedded_blob_data_: .byte 0
    .section .note.GNU-stack, "", @progbits
