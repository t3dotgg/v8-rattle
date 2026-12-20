// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/unwinder.cc

use crate::experimental::redline::core_::tunable::Call;
use crate::include::v8_unwinder::{JSEntryStubs, MemoryRange, RegisterState, Unwinder};
use crate::lib::algorithm::upper_bound_with_comp;
use crate::src::diagnostics::x64::unwinder_x64::get_callee_saved_registers_from_entry_frame;
use crate::src::execution::frame_constants::CommonFrameConstants;

pub unsafe fn load(address: usize) -> usize { *(address as *mut usize) }

pub unsafe fn calculate_end(start: *const rt::c_void, length_in_bytes: usize) -> *const u8 {
    // Given that the length of the memory range is in bytes and it is not
    // necessarily aligned, we need to do the pointer arithmetic in uint8_t* here.
    let start_as_byte = start as *const u8;
    start_as_byte.add(length_in_bytes)
}

pub unsafe fn pcis_in_code_range(code_range: MemoryRange, pc: *mut rt::c_void) -> bool {
    pc as *const rt::c_void >= code_range.start
        && (pc as *const rt::c_void) < calculate_end(code_range.start, code_range.length_in_bytes) as *const rt::c_void
}

/// This relies on the fact that the code pages are ordered, and that they don't
/// overlap.
pub unsafe fn pcis_in_code_pages(
    code_pages_length: usize,
    code_pages: *const MemoryRange,
    pc: *mut rt::c_void,
) -> bool {
    let fake_range = MemoryRange { start: pc, length_in_bytes: 1 };
    let mut it = upper_bound_with_comp::<*const MemoryRange, MemoryRange, PCIsInCodePagesClosure>(
        code_pages,
        code_pages.add(code_pages_length),
        &raw const fake_range,
        PCIsInCodePagesClosure { _empty: 0 },
    );
    if it == code_pages {
        return false;
    }
    it = it.sub(1);
    (*it).start <= pc as *const rt::c_void
        && (pc as *const rt::c_void) < calculate_end((*it).start, (*it).length_in_bytes) as *const rt::c_void
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PCIsInCodePagesClosure {
    pub _empty: u8,
}

impl PCIsInCodePagesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: MemoryRange, b: MemoryRange) -> bool { a.start < b.start }
}

impl Call<MemoryRange, MemoryRange, bool> for PCIsInCodePagesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: MemoryRange, b: MemoryRange) -> bool {
        PCIsInCodePagesClosure::call(this, a, b)
    }
}

pub unsafe fn is_in_js_entry_range(entry_stubs: *const JSEntryStubs, pc: *mut rt::c_void) -> bool {
    pcis_in_code_range((*entry_stubs).js_entry_stub.code, pc)
        || pcis_in_code_range((*entry_stubs).js_construct_entry_stub.code, pc)
        || pcis_in_code_range((*entry_stubs).js_run_microtasks_entry_stub.code, pc)
}

pub unsafe fn is_in_unsafe_js_entry_range(entry_stubs: *const JSEntryStubs, pc: *mut rt::c_void) -> bool {
    is_in_js_entry_range(entry_stubs, pc)
}

pub unsafe fn address_is_in_stack(
    address: *const rt::c_void,
    stack_base: *const rt::c_void,
    stack_top: *const rt::c_void,
) -> bool {
    address <= stack_base && address >= stack_top
}

pub unsafe fn get_return_address_from_fp(
    fp: *mut rt::c_void,
    pc: *mut rt::c_void,
    entry_stubs: *const JSEntryStubs,
) -> *mut rt::c_void {
    let caller_pc_offset = CommonFrameConstants::CALLER_PC_OFFSET;
    let ret_addr = load((fp as usize).wrapping_add(caller_pc_offset as usize));
    ret_addr as *mut rt::c_void
}

pub unsafe fn get_caller_fp_from_fp(
    fp: *mut rt::c_void,
    pc: *mut rt::c_void,
    entry_stubs: *const JSEntryStubs,
) -> *mut rt::c_void {
    let caller_fp_offset = CommonFrameConstants::CALLER_FP_OFFSET;
    load(fp as usize + caller_fp_offset as usize) as *mut rt::c_void
}

pub unsafe fn get_caller_sp_from_fp(
    fp: *mut rt::c_void,
    pc: *mut rt::c_void,
    entry_stubs: *const JSEntryStubs,
) -> *mut rt::c_void {
    let caller_sp_offset = CommonFrameConstants::CALLER_SP_OFFSET;
    (fp as usize).wrapping_add(caller_sp_offset as usize) as *mut rt::c_void
}

impl Unwinder {
    /// *
    /// Attempt to unwind the stack to the most recent C++ frame. This function is
    /// signal-safe and does not access any V8 state and thus doesn't require an
    /// Isolate.
    ///
    /// The unwinder needs to know the location of the JS Entry Stub (a piece of
    /// code that is run when C++ code calls into generated JS code). This is used
    /// for edge cases where the current frame is being constructed or torn down
    /// when the stack sample occurs.
    ///
    /// The unwinder also needs the virtual memory range of all possible V8 code
    /// objects. There are two ranges required - the heap code range and the range
    /// for code embedded in the binary.
    ///
    /// Available on x64, ARM64 and ARM32.
    ///
    /// \param code_pages A list of all of the ranges in which V8 has allocated
    /// executable code. The caller should obtain this list by calling
    /// Isolate::copy_code_pages() during the same interrupt/thread suspension that
    /// captures the stack.
    /// \param register_state The current registers. This is an in-out param that
    /// will be overwritten with the register values after unwinding, on success.
    /// \param stack_base The resulting stack pointer and frame pointer values are
    /// bounds-checked against the stack_base and the original stack pointer value
    /// to ensure that they are valid locations in the given stack. If these values
    /// or any intermediate frame pointer values used during unwinding are ever out
    /// of these bounds, unwinding will fail.
    ///
    /// \return True on success.
    pub unsafe fn try_unwind_v8_frames(
        entry_stubs: *const JSEntryStubs,
        code_pages_length: usize,
        code_pages: *const MemoryRange,
        register_state: *mut RegisterState,
        stack_base: *const rt::c_void,
    ) -> bool {
        let stack_top = (*register_state).sp as *const rt::c_void;
        let mut pc = (*register_state).pc;
        if Self::pcis_in_v8(code_pages_length, code_pages, pc) && !is_in_unsafe_js_entry_range(entry_stubs, pc) {
            let mut current_fp = (*register_state).fp;
            if !address_is_in_stack(current_fp, stack_base, stack_top) {
                return false;
            }
            // Peek at the return address that the caller pushed. If it's in V8, then we
            // assume the caller frame is a JS frame and continue to unwind.
            let mut next_pc = get_return_address_from_fp(current_fp, pc, entry_stubs);
            while Self::pcis_in_v8(code_pages_length, code_pages, next_pc) {
                current_fp = get_caller_fp_from_fp(current_fp, pc, entry_stubs);
                if !address_is_in_stack(current_fp, stack_base, stack_top) {
                    return false;
                }
                pc = next_pc;
                next_pc = get_return_address_from_fp(current_fp, pc, entry_stubs);
            }
            let final_sp = get_caller_sp_from_fp(current_fp, pc, entry_stubs);
            if !address_is_in_stack(final_sp, stack_base, stack_top) {
                return false;
            }
            (*register_state).sp = final_sp;
            // We don't check that the final FP value is within the stack bounds because
            // this is just the rbp value that JSEntryStub pushed. On platforms like
            // Win64 this is not used as a dedicated FP register, and could contain
            // anything.
            let final_fp = get_caller_fp_from_fp(current_fp, pc, entry_stubs);
            (*register_state).fp = final_fp;
            (*register_state).pc = next_pc;
            // Link register no longer valid after unwinding.
            (*register_state).lr = std::ptr::null_mut::<rt::c_void>();
            if is_in_js_entry_range(entry_stubs, pc) {
                get_callee_saved_registers_from_entry_frame(current_fp, register_state);
            }
            return true;
        }
        false
    }

    /// *
    /// Whether the PC is within the V8 code range represented by code_pages.
    ///
    /// If this returns false, then calling UnwindV8Frames() with the same PC
    /// and unwind_state will always fail. If it returns true, then unwinding may
    /// (but not necessarily) be successful.
    ///
    /// Available on x64, ARM64 and ARM32
    pub unsafe fn pcis_in_v8(code_pages_length: usize, code_pages: *const MemoryRange, pc: *mut rt::c_void) -> bool {
        !pc.is_null() && pcis_in_code_pages(code_pages_length, code_pages, pc)
    }
}
