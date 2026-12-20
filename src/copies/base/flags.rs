// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use crate::lib::atomic::{AtomicBaseTrue, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::initializer_list::initializer_list;
use crate::src::base::flags::{
    BytecodeGraphBuilderFlags, CheckMapsFlags, DefineKeyedOwnPropertyFlags, DefineKeyedOwnPropertyInLiteralFlags,
    Flags, FlagsIsolateExecutionModeFlag, GCFlags, IsolateMarkingFlags, ParseFunctionFlags, bitand,
};
use crate::src::builtins::builtins::JSBuiltinStateFlag;
use crate::src::codegen::interface_descriptors::CallInterfaceDescriptorDataFlag;
use crate::src::common::globals::{
    DefineKeyedOwnPropertyFlag, DefineKeyedOwnPropertyInLiteralFlag, IsolateExecutionModeFlag, IsolateMarkingFlag,
};
use crate::src::compiler::js_call_reducer::JSCallReducerFlag;
use crate::src::compiler::js_native_context_specialization::JSNativeContextSpecializationFlag;
use crate::src::compiler::js_type_hint_lowering::JSTypeHintLoweringFlag;
use crate::src::compiler::linkage::CallDescriptorFlag;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::scheduler::SchedulerFlag;
use crate::src::compiler::simplified_operator::{CheckBoundsFlag, CheckMapsFlag};
use crate::src::compiler::turbofan_typer::TyperFlag;
use crate::src::debug::debug_interface::NativeAccessorType;
use crate::src::heap::cppgc_js::cpp_heap::GarbageCollectionFlagValues;
use crate::src::heap::heap::GCFlag;
use crate::src::heap::memory_chunk::MemoryChunkFlag;
use crate::src::objects::js_regexp::JSRegExpFlag;
use crate::src::objects::string::Utf8EncodingFlag;
use crate::src::parsing::parser_base::ParseFunctionFlag;

impl FlagsIsolateExecutionModeFlag {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { mask: atomic::<u8, AtomicBaseTrue<u8>>::from_d(0), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_flag_isolate_execution_mode_flag(flag: IsolateExecutionModeFlag) -> Self {
        Self { mask: atomic::<u8, AtomicBaseTrue<u8>>::from_d(flag as u8), _of: std::marker::PhantomData }
    }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn construct(this: *mut Self, flags: initializer_list<IsolateExecutionModeFlag>) {
        *this = Self::new();
        for flag in rt::values(flags.begin(), flags.end()) {
            AtomicBaseTrue::<u8>::bitor_assign(&raw mut (*this).mask as *mut AtomicBaseTrue<u8>, flag as u8);
        }
    }

    #[inline]
    pub unsafe fn with_mask_isolate_execution_mode_flag(mask: u8) -> Self {
        Self { mask: atomic::<u8, AtomicBaseTrue<u8>>::from_d(mask), _of: std::marker::PhantomData }
    }

    /// Sets or clears given flag.
    #[inline]
    pub unsafe fn set_isolate_execution_mode_flag(
        this: *mut Self,
        flag: IsolateExecutionModeFlag,
        value: bool,
    ) -> *mut Self {
        Self::set_2(this, &mut Self::from_flag_isolate_execution_mode_flag(flag), value)
    }

    /// Sets or clears given flags.
    #[inline]
    pub unsafe fn set_2(this: *mut Self, flags: *const Self, value: bool) -> *mut Self {
        if value {
            return Self::bitor_assign_2(this, flags);
        }
        {
            let mut t = rt::room!(Self);
            Self::bitnot(&raw mut t, flags);
            Self::bitand_assign_flags(this, &raw mut t)
        }
    }

    #[inline]
    pub unsafe fn bitand_assign_flags(this: *mut Self, flags: *const Self) -> *mut Self {
        AtomicBaseTrue::<u8>::bitand_assign(
            &raw mut (*this).mask as *mut AtomicBaseTrue<u8>,
            __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::to_u8(
                &raw const (*flags).mask as *const __atomic_base<u8, __cxx_atomic_base_impl<u8>>,
            ),
        );
        this
    }

    #[inline]
    pub unsafe fn bitor_assign_2(this: *mut Self, flags: *const Self) -> *mut Self {
        AtomicBaseTrue::<u8>::bitor_assign(
            &raw mut (*this).mask as *mut AtomicBaseTrue<u8>,
            __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::to_u8(
                &raw const (*flags).mask as *const __atomic_base<u8, __cxx_atomic_base_impl<u8>>,
            ),
        );
        this
    }

    #[inline]
    pub unsafe fn bitnot(ret: *mut Self, this: *const Self) {
        *ret = Self::with_mask_isolate_execution_mode_flag(!__atomic_base::<u8, __cxx_atomic_base_impl<u8>>::to_u8(
            &raw const (*this).mask as *const __atomic_base<u8, __cxx_atomic_base_impl<u8>>,
        ));
    }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_u8(this: *const Self) -> u8 {
        __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::to_u8(
            &raw const (*this).mask as *const __atomic_base<u8, __cxx_atomic_base_impl<u8>>,
        )
    }
}

impl Flags<MemoryChunkFlag, usize> {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_flag_memory_chunk_flag(flag: MemoryChunkFlag) -> Self {
        Self { mask: flag as usize, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn eq(self, flags: Self) -> bool { self.mask == flags.mask }

    #[inline]
    pub unsafe fn without(this: *const Self, flags: Self) -> Self { bitand_memory_chunk_flag(*this, flags.bitnot()) }

    #[inline]
    pub unsafe fn bitand_assign_flags(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask &= flags.mask;
        this
    }

    #[inline]
    pub unsafe fn bitor_assign_2(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask |= flags.mask;
        this
    }

    #[inline]
    pub unsafe fn bitnot(self) -> Self { Self::with_mask(!self.mask) }

    #[inline]
    pub unsafe fn to_usize(self) -> usize { self.mask }
}

impl Flags<NativeAccessorType, i32> {
    #[inline]
    pub unsafe fn from_flag_native_accessor_type(flag: NativeAccessorType) -> Self {
        Self { mask: flag as i32, _of: std::marker::PhantomData }
    }
}

impl Flags<JSBuiltinStateFlag, i32> {
    #[inline]
    pub unsafe fn from_flag_js_builtin_state_flag(flag: JSBuiltinStateFlag) -> Self {
        Self { mask: flag as i32, _of: std::marker::PhantomData }
    }
}

impl Flags<CallInterfaceDescriptorDataFlag, u32> {
    #[inline]
    pub unsafe fn from_flag_call_interface_descriptor_data_flag(flag: CallInterfaceDescriptorDataFlag) -> Self {
        Self { mask: flag as u32, _of: std::marker::PhantomData }
    }
}

impl Flags<GarbageCollectionFlagValues, u8> {
    #[inline]
    pub unsafe fn from_flag_garbage_collection_flag_values(flag: GarbageCollectionFlagValues) -> Self {
        Self { mask: flag as u8, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn eq_2(self, flag: GarbageCollectionFlagValues) -> bool { self.mask as i32 == flag as i32 }
}

impl DefineKeyedOwnPropertyFlags {
    #[inline]
    pub unsafe fn from_flag_define_keyed_own_property_flag(flag: DefineKeyedOwnPropertyFlag) -> Self {
        Self { mask: flag as i32, _of: std::marker::PhantomData }
    }
}

impl DefineKeyedOwnPropertyInLiteralFlags {
    #[inline]
    pub unsafe fn from_flag_define_keyed_own_property_in_literal_flag(
        flag: DefineKeyedOwnPropertyInLiteralFlag,
    ) -> Self {
        Self { mask: flag as i32, _of: std::marker::PhantomData }
    }
}

impl GCFlags {
    #[inline]
    pub unsafe fn from_flag_gc_flag(flag: GCFlag) -> Self { Self { mask: flag as u8, _of: std::marker::PhantomData } }
}

impl IsolateMarkingFlags {
    #[inline]
    pub unsafe fn from_flag_isolate_marking_flag(flag: IsolateMarkingFlag) -> Self {
        Self { mask: flag as u8, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn eq_2(self, flag: IsolateMarkingFlag) -> bool { self.mask as i32 == flag as i32 }

    #[inline]
    pub unsafe fn set_2(this: *mut Self, flags: *const Self, value: bool) -> *mut Self {
        if value {
            return Self::bitor_assign_2(this, *flags);
        }
        Self::bitand_assign_flags(this, (*flags).bitnot())
    }

    #[inline]
    pub unsafe fn contains(self, flags: Self) -> bool { (self.mask & flags.mask) == flags.mask }
}

impl Flags<JSRegExpFlag, u32> {
    #[inline]
    pub unsafe fn from_flag_js_regexp_flag(flag: JSRegExpFlag) -> Self {
        Self { mask: flag as u32, _of: std::marker::PhantomData }
    }
}

impl ParseFunctionFlags {
    #[inline]
    pub unsafe fn from_flag_parse_function_flag(flag: ParseFunctionFlag) -> Self {
        Self { mask: flag as u8, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn eq_2(self, flag: ParseFunctionFlag) -> bool { self.mask as i32 == flag as i32 }
}

impl Flags<Utf8EncodingFlag, i32> {
    #[inline]
    pub unsafe fn from_flag_utf8_encoding_flag(flag: Utf8EncodingFlag) -> Self {
        Self { mask: flag as i32, _of: std::marker::PhantomData }
    }
}

impl Flags<CallDescriptorFlag, u32> {
    #[inline]
    pub unsafe fn from_flag_call_descriptor_flag(flag: CallDescriptorFlag) -> Self {
        Self { mask: flag as u32, _of: std::marker::PhantomData }
    }
}

impl CheckMapsFlags {
    #[inline]
    pub unsafe fn from_flag_check_maps_flag(flag: CheckMapsFlag) -> Self {
        Self { mask: flag as u8, _of: std::marker::PhantomData }
    }
}

impl Flags<JSCallReducerFlag, u32> {
    #[inline]
    pub unsafe fn from_flag_js_call_reducer_flag(flag: JSCallReducerFlag) -> Self {
        Self { mask: flag as u32, _of: std::marker::PhantomData }
    }
}

impl Flags<JSNativeContextSpecializationFlag, u32> {
    #[inline]
    pub unsafe fn from_flag_js_native_context_specialization_flag(flag: JSNativeContextSpecializationFlag) -> Self {
        Self { mask: flag as u32, _of: std::marker::PhantomData }
    }
}

impl Flags<JSTypeHintLoweringFlag, u32> {
    #[inline]
    pub unsafe fn from_flag_js_type_hint_lowering_flag(flag: JSTypeHintLoweringFlag) -> Self {
        Self { mask: flag as u32, _of: std::marker::PhantomData }
    }
}

impl Flags<OperatorProperty, u8> {
    #[inline]
    pub unsafe fn from_flag_operator_property(flag: OperatorProperty) -> Self {
        Self { mask: flag as u8, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn eq_2(self, flag: OperatorProperty) -> bool { self.mask as i32 == flag as i32 }
}

impl Flags<SchedulerFlag, u32> {
    #[inline]
    pub unsafe fn from_flag_scheduler_flag(flag: SchedulerFlag) -> Self {
        Self { mask: flag as u32, _of: std::marker::PhantomData }
    }
}

impl Flags<TyperFlag, u8> {
    #[inline]
    pub unsafe fn from_flag_typer_flag(flag: TyperFlag) -> Self {
        Self { mask: flag as u8, _of: std::marker::PhantomData }
    }
}

impl Flags<i32, i32, i32> {
    #[inline]
    pub unsafe fn eq(self, flags: Self) -> bool { self.mask == flags.mask }

    #[inline]
    pub unsafe fn ne(self, flags: Self) -> bool { !self.eq(flags) }

    #[inline]
    pub unsafe fn set_2(this: *mut Self, flags: *const Self, value: bool) -> *mut Self {
        if value {
            return Self::bitor_assign_2(this, *flags);
        }
        Self::bitand_assign_flags(this, (*flags).bitnot())
    }
}

impl BytecodeGraphBuilderFlags {
    #[inline]
    pub unsafe fn without(this: *const Self, flags: Self) -> Self { bitand::<CheckBoundsFlag>(*this, flags.bitnot()) }
}

#[inline]
pub unsafe fn hash_value(flags: Flags<CallDescriptorFlag, u32>) -> usize { flags.mask as usize }

#[inline]
pub unsafe fn bitand_memory_chunk_flag(
    flags1: Flags<MemoryChunkFlag, usize>,
    flags2: Flags<MemoryChunkFlag, usize>,
) -> Flags<MemoryChunkFlag, usize> {
    <Flags<MemoryChunkFlag, usize>>::with_mask(flags1.mask & flags2.mask)
}

#[inline]
pub unsafe fn bitand_isolate_execution_mode_flag(
    ret: *mut FlagsIsolateExecutionModeFlag,
    flags1: *const FlagsIsolateExecutionModeFlag,
    flags2: *const FlagsIsolateExecutionModeFlag,
) {
    *ret = FlagsIsolateExecutionModeFlag::with_mask_isolate_execution_mode_flag(
        __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::to_u8(
            &raw const (*flags1).mask as *const __atomic_base<u8, __cxx_atomic_base_impl<u8>>,
        ) & __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::to_u8(
            &raw const (*flags2).mask as *const __atomic_base<u8, __cxx_atomic_base_impl<u8>>,
        ),
    );
}

#[inline]
pub unsafe fn bitand_isolate_execution_mode_flag_2(
    ret: *mut FlagsIsolateExecutionModeFlag,
    flags: *const FlagsIsolateExecutionModeFlag,
    flag: IsolateExecutionModeFlag,
) {
    bitand_isolate_execution_mode_flag(
        ret,
        flags,
        &mut FlagsIsolateExecutionModeFlag::from_flag_isolate_execution_mode_flag(flag),
    );
}

#[inline]
pub unsafe fn bitor(
    flags1: Flags<MemoryChunkFlag, usize>,
    flags2: Flags<MemoryChunkFlag, usize>,
) -> Flags<MemoryChunkFlag, usize> {
    <Flags<MemoryChunkFlag, usize>>::with_mask(flags1.mask | flags2.mask)
}
