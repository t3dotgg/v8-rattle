// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/member-storage.h

use crate::include::cppgc::internal::api_constants::kPointerCompressionShift;
use crate::include::cppgc::internal::member_storage::{CageBaseGlobal, CompressedPointer};
use crate::test_::unittests::heap::cppgc::member_unittest::MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_call_Lambda;

impl CompressedPointer {
    #[inline(always)]
    pub unsafe fn internal_VisitPossiblePointers_Lambda_void_ptr_Lambda_200_cd63e(
        address: *const rt::c_void,
        callback: MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_call_Lambda,
    ) {
        let base = CageBaseGlobal::Get();
        // We may have random compressed pointers on stack (e.g. due to inlined
        // collections). These could be present in both halfwords.
        let compressed_low = address as usize as u32;
        MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_call_Lambda::call(
            &raw const callback,
            Self::Decompress_usize(compressed_low, base),
        );
        let compressed_high = (address as usize).wrapping_shr((size_of::<u32>() * 8) as u32) as u32;
        MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_call_Lambda::call(
            &raw const callback,
            Self::Decompress_usize(compressed_high, base),
        );
        // Iterate possible intermediate values, see `Decompress()`. The intermediate
        // value of decompressing is a 64-bit value where 35 bits are the offset. We
        // don't assume sign extension is stored and recover that part.
        //
        // Note that this case conveniently also recovers the full pointer.
        let intermediate_sign_extended: usize =
            address as usize | CompressedPointer_VisitPossiblePointers_Lambda_kSignExtensionMask;
        MemberTest_CompressedPointerFindCandidates_Test_TestBody_Lambda_call_Lambda::call(
            &raw const callback,
            (intermediate_sign_extended & base) as *mut rt::c_void,
        );
    }
}

// Iterate possible intermediate values, see `Decompress()`. The intermediate
// value of decompressing is a 64-bit value where 35 bits are the offset. We
// don't assume sign extension is stored and recover that part.
//
// Note that this case conveniently also recovers the full pointer.
pub const CompressedPointer_VisitPossiblePointers_Lambda_kBitForIntermediateValue: usize =
    size_of::<u32>() * 8 + kPointerCompressionShift as usize;

pub const CompressedPointer_VisitPossiblePointers_Lambda_kSignExtensionMask: usize =
    !((1 << CompressedPointer_VisitPossiblePointers_Lambda_kBitForIntermediateValue) - 1);
