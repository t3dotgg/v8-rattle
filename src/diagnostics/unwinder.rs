// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/unwinder.cc

use crate::include::v8_unwinder::{JSEntryStubs, MemoryRange, RegisterState, Unwinder};
use crate::src::copies::lib::__algorithm::upper_bound::upper_bound_521c;
use crate::src::diagnostics::x64::unwinder_x64::GetCalleeSavedRegistersFromEntryFrame;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::pointer_authentication::PointerAuthentication;

pub unsafe fn Load(address: usize) -> usize { *(address as *mut usize) }

pub unsafe fn CalculateEnd(start: *const rt::c_void, length_in_bytes: usize) -> *const u8 {
    // Given that the length of the memory range is in bytes and it is not
    // necessarily aligned, we need to do the pointer arithmetic in uint8_t* here.
    let start_as_byte = start as *const u8;
    start_as_byte.add(length_in_bytes)
}

pub unsafe fn PCIsInCodeRange(code_range: MemoryRange, pc: *mut rt::c_void) -> bool {
    pc as *const rt::c_void >= code_range.start
        && (pc as *const rt::c_void) < CalculateEnd(code_range.start, code_range.length_in_bytes) as *const rt::c_void
}

// This relies on the fact that the code pages are ordered, and that they don't
// overlap.
pub unsafe fn PCIsInCodePages(code_pages_length: usize, code_pages: *const MemoryRange, pc: *mut rt::c_void) -> bool {
    let fake_range = MemoryRange { start: pc, length_in_bytes: 1 };
    let mut it = upper_bound_521c(
        code_pages,
        code_pages.add(code_pages_length),
        &raw const fake_range,
        PCIsInCodePages_Lambda { _empty: 0 },
    );
    if it == code_pages {
        return false;
    }
    it = it.sub(1);
    (*it).start <= pc as *const rt::c_void
        && (pc as *const rt::c_void) < CalculateEnd((*it).start, (*it).length_in_bytes) as *const rt::c_void
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PCIsInCodePages_Lambda {
    pub _empty: u8,
}

impl PCIsInCodePages_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: MemoryRange, b: MemoryRange) -> bool { a.start < b.start }
}

pub unsafe fn IsInJSEntryRange(entry_stubs: *const JSEntryStubs, pc: *mut rt::c_void) -> bool {
    PCIsInCodeRange((*entry_stubs).js_entry_stub.code, pc)
        || PCIsInCodeRange((*entry_stubs).js_construct_entry_stub.code, pc)
        || PCIsInCodeRange((*entry_stubs).js_run_microtasks_entry_stub.code, pc)
}

pub unsafe fn IsInUnsafeJSEntryRange(entry_stubs: *const JSEntryStubs, pc: *mut rt::c_void) -> bool {
    IsInJSEntryRange(entry_stubs, pc)
}

pub unsafe fn AddressIsInStack(
    address: *const rt::c_void,
    stack_base: *const rt::c_void,
    stack_top: *const rt::c_void,
) -> bool {
    address <= stack_base && address >= stack_top
}

pub unsafe fn GetReturnAddressFromFP(
    fp: *mut rt::c_void,
    pc: *mut rt::c_void,
    entry_stubs: *const JSEntryStubs,
) -> *mut rt::c_void {
    let caller_pc_offset: i32 = CommonFrameConstants::kCallerPCOffset;
    let ret_addr = Load((fp as usize).wrapping_add(caller_pc_offset as usize));
    PointerAuthentication::StripPAC(ret_addr) as *mut rt::c_void
}

pub unsafe fn GetCallerFPFromFP(
    fp: *mut rt::c_void,
    pc: *mut rt::c_void,
    entry_stubs: *const JSEntryStubs,
) -> *mut rt::c_void {
    let caller_fp_offset: i32 = CommonFrameConstants::kCallerFPOffset;
    Load((fp as usize).wrapping_add(caller_fp_offset as usize)) as *mut rt::c_void
}

pub unsafe fn GetCallerSPFromFP(
    fp: *mut rt::c_void,
    pc: *mut rt::c_void,
    entry_stubs: *const JSEntryStubs,
) -> *mut rt::c_void {
    let caller_sp_offset: i32 = CommonFrameConstants::kCallerSPOffset;
    (fp as usize).wrapping_add(caller_sp_offset as usize) as *mut rt::c_void
}

impl Unwinder {
    pub unsafe fn TryUnwindV8Frames(
        entry_stubs: *const JSEntryStubs,
        code_pages_length: usize,
        code_pages: *const MemoryRange,
        register_state: *mut RegisterState,
        stack_base: *const rt::c_void,
    ) -> bool {
        let stack_top = (*register_state).sp as *const rt::c_void;
        let mut pc = (*register_state).pc;
        if Self::PCIsInV8(code_pages_length, code_pages, pc) && !IsInUnsafeJSEntryRange(entry_stubs, pc) {
            let mut current_fp = (*register_state).fp;
            if !AddressIsInStack(current_fp, stack_base, stack_top) {
                return false;
            }
            // Peek at the return address that the caller pushed. If it's in V8, then we
            // assume the caller frame is a JS frame and continue to unwind.
            let mut next_pc = GetReturnAddressFromFP(current_fp, pc, entry_stubs);
            while Self::PCIsInV8(code_pages_length, code_pages, next_pc) {
                current_fp = GetCallerFPFromFP(current_fp, pc, entry_stubs);
                if !AddressIsInStack(current_fp, stack_base, stack_top) {
                    return false;
                }
                pc = next_pc;
                next_pc = GetReturnAddressFromFP(current_fp, pc, entry_stubs);
            }
            let final_sp = GetCallerSPFromFP(current_fp, pc, entry_stubs);
            if !AddressIsInStack(final_sp, stack_base, stack_top) {
                return false;
            }
            (*register_state).sp = final_sp;
            // We don't check that the final FP value is within the stack bounds because
            // this is just the rbp value that JSEntryStub pushed. On platforms like
            // Win64 this is not used as a dedicated FP register, and could contain
            // anything.
            let final_fp = GetCallerFPFromFP(current_fp, pc, entry_stubs);
            (*register_state).fp = final_fp;
            (*register_state).pc = next_pc;
            // Link register no longer valid after unwinding.
            (*register_state).lr = std::ptr::null_mut::<rt::c_void>();
            if IsInJSEntryRange(entry_stubs, pc) {
                GetCalleeSavedRegistersFromEntryFrame(current_fp, register_state);
            }
            return true;
        }
        false
    }

    pub unsafe fn PCIsInV8(code_pages_length: usize, code_pages: *const MemoryRange, pc: *mut rt::c_void) -> bool {
        !pc.is_null() && PCIsInCodePages(code_pages_length, code_pages, pc)
    }
}
