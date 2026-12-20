// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/in_out_result.h

use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeeler_ExitEdge;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_out_result_988e {
    pub in_: *const MaglevLoopPeeler_ExitEdge,
    pub out: back_insert_iterator<ZoneVector<i32>>,
}
