//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/ranges_transform.h

use crate::lib::__functional::identity::identity;
use crate::lib::__functional::invoke::{invoke_Lambda_ref_ExitEdge_ref, invoke_identity_ref_ExitEdge_ref};
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__ranges::access::{begin, end};
use crate::src::copies::lib::__algorithm::in_out_result::in_out_result_988e;
use crate::src::maglev::maglev_loop_peeler::{MaglevLoopPeeler_ExitEdge, MaglevLoopPeeler_RewireLoopConnections_Lambda};
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __transform {
    pub _empty: u8,
}

impl __transform {
    #[inline]
    pub unsafe fn __unary_86ee(
        mut __first: *const MaglevLoopPeeler_ExitEdge,
        __last: *const MaglevLoopPeeler_ExitEdge,
        mut __result: back_insert_iterator<ZoneVector<i32>>,
        __operation: *mut MaglevLoopPeeler_RewireLoopConnections_Lambda,
        __projection: *mut identity,
    ) -> in_out_result_988e {
        while __first != __last {
            back_insert_iterator::<ZoneVector<i32>>::op_assign_i32_ref(
                back_insert_iterator::<ZoneVector<i32>>::op_deref(&raw mut __result),
                &mut invoke_Lambda_ref_ExitEdge_ref(
                    __operation,
                    invoke_identity_ref_ExitEdge_ref(*__projection, __first),
                ),
            );
            __first = __first.add(1);
        }
        in_out_result_988e { in_: __first, out: __result }
    }

    #[inline]
    pub unsafe fn call_bf38(
        self,
        __range: *const ZoneVector<MaglevLoopPeeler_ExitEdge>,
        __result: back_insert_iterator<ZoneVector<i32>>,
        mut __operation: MaglevLoopPeeler_RewireLoopConnections_Lambda,
        mut __projection: identity,
    ) -> in_out_result_988e {
        Self::__unary_86ee(
            begin.call_ZoneVector_ExitEdge_ref(__range),
            end.call_ZoneVector_ExitEdge_ref(__range),
            __result,
            &raw mut __operation,
            &raw mut __projection,
        )
    }
}

pub const transform: __transform = __transform { _empty: 0 };
