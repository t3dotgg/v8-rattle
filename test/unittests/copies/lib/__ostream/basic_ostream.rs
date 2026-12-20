//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/basic_ostream.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__ostream::put_character_sequence::__Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_d3f99;
use crate::lib::sstream::ostringstream;
use crate::src::compiler::turbofan_graph_visualizer::{GraphAsJSON, op_shl_GraphAsJSON_ref};
use crate::src::utils::ostreams::StdoutStream;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{RecursionGroup, op_shl_RecursionGroup};

pub unsafe fn op_shl_char_traits_i8(__os: *mut ostream, __c: i8) -> *mut ostream {
    __Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_d3f99(__os, &raw const __c, 1)
}

pub unsafe fn op_shl_ostringstream_RecursionGroup_0(
    __os: *mut ostringstream,
    __x: *const RecursionGroup,
) -> *mut ostringstream {
    op_shl_RecursionGroup(__os as *mut ostream, __x);
    __os
}

pub unsafe fn op_shl_StdoutStream_i8_array_0(__os: *mut StdoutStream, __x: *const [i8; 59]) -> *mut StdoutStream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x as *const i8);
    __os
}

pub unsafe fn op_shl_StdoutStream_GraphAsJSON_0(__os: *mut StdoutStream, __x: *const GraphAsJSON) -> *mut StdoutStream {
    op_shl_GraphAsJSON_ref(__os as *mut ostream, __x);
    __os
}
