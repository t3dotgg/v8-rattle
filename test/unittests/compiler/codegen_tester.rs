// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/codegen-tester.cc, test/unittests/compiler/codegen-tester.h

use crate::builtin_definitions::builtin;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::empty::__empty;
use crate::lib::array::{__Cr_array_8103f, __Cr_array_b7f31};
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    CmpEQImpl_void_ptr_void_ptr, CmpGTImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_16181,
    base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_d0d1d,
    base_CmpEQImpl_T_T_424_eb435,
};
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::kZapValue;
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::copies::base::logging::CmpEQImpl_isize_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi};
use crate::src::utils::memcopy::MemCopy;
use crate::src::zone::zone::Zone;
use crate::test_::common::c_signature::{
    CSignature, MachineTypeForC, MachineTypeForC_bool, MachineTypeForC_f32, MachineTypeForC_f64, MachineTypeForC_i16,
    MachineTypeForC_i32, MachineTypeForC_i32_ptr, MachineTypeForC_i8, MachineTypeForC_isize, MachineTypeForC_u16,
    MachineTypeForC_u32, MachineTypeForC_u8, MachineTypeForC_usize, MachineTypeForC_void, MachineTypeForC_void_ptr,
};
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::copies::src::base::logging::{CmpEQImpl_f32_f32, CmpEQImpl_f64_f64};
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_i16_i16;

impl Int32BinopInputShapeTester {
    pub unsafe fn TestAllInputShapes(this: *mut Self) {
        let inputs = ValueHelper::int32_vector();
        let mut num_int_inputs = inputs.size() as i32;
        if num_int_inputs > 16 {
            num_int_inputs = 16; // limit to 16 inputs
        }
        for i in -2..num_int_inputs {
            // for all left shapes
            for j in -2..num_int_inputs {
                // for all right shapes
                if i >= 0 && j >= 0 {
                    // No constant/constant combos
                    break;
                }
                rt::local!(m, RawMachineAssemblerTester_i32);
                RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
                    m,
                    (*this).isolate_,
                    (*this).zone_,
                    MachineType::Int32(),
                    MachineType::Int32(),
                );
                let _m = rt::guard(m);
                let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
                let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
                // left = Parameter | Load | Constant
                let n0: *mut Node = if i == -2 {
                    p0
                } else if i == -1 {
                    RawMachineAssembler::LoadFromPointer(
                        &raw mut (*m).base_RawMachineAssembler,
                        &raw mut (*this).input_a as *mut rt::c_void,
                        MachineType::Int32(),
                        0,
                    )
                } else {
                    RawMachineAssembler::Int32Constant(
                        &raw mut (*m).base_RawMachineAssembler,
                        *inputs.op_index(i as usize),
                    )
                };
                // right = Parameter | Load | Constant
                let n1: *mut Node = if j == -2 {
                    p1
                } else if j == -1 {
                    RawMachineAssembler::LoadFromPointer(
                        &raw mut (*m).base_RawMachineAssembler,
                        &raw mut (*this).input_b as *mut rt::c_void,
                        MachineType::Int32(),
                        0,
                    )
                } else {
                    RawMachineAssembler::Int32Constant(
                        &raw mut (*m).base_RawMachineAssembler,
                        *inputs.op_index(j as usize),
                    )
                };
                ((**((*this).gen_ as *const *const BinopGen_i32_vtable)).gen_)((*this).gen_, m, n0, n1);
                if i >= 0 {
                    (*this).input_a = *inputs.op_index(i as usize);
                    Self::RunRight(this, m);
                } else if j >= 0 {
                    (*this).input_b = *inputs.op_index(j as usize);
                    Self::RunLeft(this, m);
                } else {
                    Self::Run(this, m);
                }
            }
        }
    }

    pub unsafe fn Run(this: *mut Self, m: *mut RawMachineAssemblerTester_i32) {
        let range_1 = ValueHelper::int32_vector();
        for pl in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::int32_vector();
            for pr in rt::values(range_2.begin(), range_2.end()) {
                (*this).input_a = pl;
                (*this).input_b = pr;
                let expect: i32 = ((**((*this).gen_ as *const *const BinopGen_i32_vtable)).expected)(
                    (*this).gen_,
                    (*this).input_a,
                    (*this).input_b,
                );
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, (*this).input_a, (*this).input_b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m->Call(input_a, input_b)");
            }
        }
    }

    pub unsafe fn RunLeft(this: *mut Self, m: *mut RawMachineAssemblerTester_i32) {
        let range_1 = ValueHelper::uint32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            (*this).input_a = i as i32;
            let expect: i32 = ((**((*this).gen_ as *const *const BinopGen_i32_vtable)).expected)(
                (*this).gen_,
                (*this).input_a,
                (*this).input_b,
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                expect,
                CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, (*this).input_a, (*this).input_b),
            );
            rt::check!(_cmp, V8_Fatal, c"expect == m->Call(input_a, input_b)");
        }
    }

    pub unsafe fn RunRight(this: *mut Self, m: *mut RawMachineAssemblerTester_i32) {
        let range_1 = ValueHelper::uint32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            (*this).input_b = i as i32;
            let expect: i32 = ((**((*this).gen_ as *const *const BinopGen_i32_vtable)).expected)(
                (*this).gen_,
                (*this).input_a,
                (*this).input_b,
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                expect,
                CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, (*this).input_a, (*this).input_b),
            );
            rt::check!(_cmp, V8_Fatal, c"expect == m->Call(input_a, input_b)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_bool {
    pub base_CallHelper_bool: CallHelper<bool>,
    pub base_RawMachineAssembler: RawMachineAssembler,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_vtable<ReturnType, T> {
    pub destroy: unsafe fn(*mut T),
    pub delete: unsafe fn(*mut T),
    pub Generate: unsafe fn(*mut T) -> usize,
    pub _of: std::marker::PhantomData<ReturnType>,
}

impl rt::Destroy for RawMachineAssemblerTester_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_bool) { RawMachineAssemblerTester_bool::dtor(this) }
}

pub static RawMachineAssemblerTester_bool_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<bool, RawMachineAssemblerTester_bool>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<bool, RawMachineAssemblerTester_bool> {
        destroy: RawMachineAssemblerTester_bool::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_bool::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_bool::Generate,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_f64 {
    pub base_CallHelper_f64: CallHelper<f64>,
    pub base_RawMachineAssembler: RawMachineAssembler,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

impl rt::Destroy for RawMachineAssemblerTester_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_f64) { RawMachineAssemblerTester_f64::dtor(this) }
}

pub static RawMachineAssemblerTester_f64_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<f64, RawMachineAssemblerTester_f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<f64, RawMachineAssemblerTester_f64> {
        destroy: RawMachineAssemblerTester_f64::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_f64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_f64::Generate,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_i32_ptr {
    pub base_CallHelper_i32_ptr: CallHelper<*mut i32>,
    pub base_RawMachineAssembler: RawMachineAssembler,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

impl rt::Destroy for RawMachineAssemblerTester_i32_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_i32_ptr) { RawMachineAssemblerTester_i32_ptr::dtor(this) }
}

pub static RawMachineAssemblerTester_i32_ptr_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<*mut i32, RawMachineAssemblerTester_i32_ptr>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<*mut i32, RawMachineAssemblerTester_i32_ptr> {
        destroy: RawMachineAssemblerTester_i32_ptr::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_i32_ptr::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_i32_ptr::Generate,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_i32 {
    pub base_CallHelper_i32: CallHelper<i32>,
    pub base_RawMachineAssembler: RawMachineAssembler,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

impl rt::Destroy for RawMachineAssemblerTester_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_i32) { RawMachineAssemblerTester_i32::dtor(this) }
}

pub static RawMachineAssemblerTester_i32_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<i32, RawMachineAssemblerTester_i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<i32, RawMachineAssemblerTester_i32> {
        destroy: RawMachineAssemblerTester_i32::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_i32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_i32::Generate,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_isize {
    pub base_CallHelper_isize: CallHelper<isize>,
    pub base_RawMachineAssembler: RawMachineAssembler,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

impl rt::Destroy for RawMachineAssemblerTester_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_isize) { RawMachineAssemblerTester_isize::dtor(this) }
}

pub static RawMachineAssemblerTester_isize_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<isize, RawMachineAssemblerTester_isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<isize, RawMachineAssemblerTester_isize> {
        destroy: RawMachineAssemblerTester_isize::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_isize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_isize::Generate,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_i16 {
    pub base_CallHelper_i16: CallHelper<i16>,
    pub base_RawMachineAssembler: RawMachineAssembler,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

impl rt::Destroy for RawMachineAssemblerTester_i16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_i16) { RawMachineAssemblerTester_i16::dtor(this) }
}

pub static RawMachineAssemblerTester_i16_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<i16, RawMachineAssemblerTester_i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<i16, RawMachineAssemblerTester_i16> {
        destroy: RawMachineAssemblerTester_i16::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_i16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_i16::Generate,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_i8 {
    pub base_CallHelper_i8: CallHelper<i8>,
    pub base_RawMachineAssembler: RawMachineAssembler,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

impl rt::Destroy for RawMachineAssemblerTester_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_i8) { RawMachineAssemblerTester_i8::dtor(this) }
}

pub static RawMachineAssemblerTester_i8_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<i8, RawMachineAssemblerTester_i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<i8, RawMachineAssemblerTester_i8> {
        destroy: RawMachineAssemblerTester_i8::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_i8::Generate,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_u8 {
    pub base_CallHelper_u8: CallHelper<u8>,
    pub base_RawMachineAssembler: RawMachineAssembler,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

impl rt::Destroy for RawMachineAssemblerTester_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_u8) { RawMachineAssemblerTester_u8::dtor(this) }
}

pub static RawMachineAssemblerTester_u8_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<u8, RawMachineAssemblerTester_u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<u8, RawMachineAssemblerTester_u8> {
        destroy: RawMachineAssemblerTester_u8::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_u8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_u8::Generate,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_u32 {
    pub base_CallHelper_u32: CallHelper<u32>,
    pub base_RawMachineAssembler: RawMachineAssembler,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

impl rt::Destroy for RawMachineAssemblerTester_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_u32) { RawMachineAssemblerTester_u32::dtor(this) }
}

pub static RawMachineAssemblerTester_u32_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<u32, RawMachineAssemblerTester_u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<u32, RawMachineAssemblerTester_u32> {
        destroy: RawMachineAssemblerTester_u32::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_u32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_u32::Generate,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_usize {
    pub base_CallHelper_usize: CallHelper<usize>,
    pub base_RawMachineAssembler: RawMachineAssembler,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

impl rt::Destroy for RawMachineAssemblerTester_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_usize) { RawMachineAssemblerTester_usize::dtor(this) }
}

pub static RawMachineAssemblerTester_usize_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<usize, RawMachineAssemblerTester_usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<usize, RawMachineAssemblerTester_usize> {
        destroy: RawMachineAssemblerTester_usize::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_usize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_usize::Generate,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_u16 {
    pub base_CallHelper_u16: CallHelper<u16>,
    pub base_RawMachineAssembler: RawMachineAssembler,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

impl rt::Destroy for RawMachineAssemblerTester_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_u16) { RawMachineAssemblerTester_u16::dtor(this) }
}

pub static RawMachineAssemblerTester_u16_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<u16, RawMachineAssemblerTester_u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<u16, RawMachineAssemblerTester_u16> {
        destroy: RawMachineAssemblerTester_u16::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_u16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_u16::Generate,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_Tagged_Object {
    pub base_CallHelper_Tagged_Object: CallHelper<Tagged_Object>,
    pub base_RawMachineAssembler: RawMachineAssembler,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

impl rt::Destroy for RawMachineAssemblerTester_Tagged_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_Tagged_Object) {
        RawMachineAssemblerTester_Tagged_Object::dtor(this)
    }
}

pub static RawMachineAssemblerTester_Tagged_Object_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<Tagged_Object, RawMachineAssemblerTester_Tagged_Object>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<Tagged_Object, RawMachineAssemblerTester_Tagged_Object> {
        destroy: RawMachineAssemblerTester_Tagged_Object::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_Tagged_Object::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_Tagged_Object::Generate,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_void_ptr {
    pub base_CallHelper_void_ptr: CallHelper<*mut rt::c_void>,
    pub base_RawMachineAssembler: RawMachineAssembler,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

impl rt::Destroy for RawMachineAssemblerTester_void_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_void_ptr) { RawMachineAssemblerTester_void_ptr::dtor(this) }
}

pub static RawMachineAssemblerTester_void_ptr_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<*mut rt::c_void, RawMachineAssemblerTester_void_ptr>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<*mut rt::c_void, RawMachineAssemblerTester_void_ptr> {
        destroy: RawMachineAssemblerTester_void_ptr::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_void_ptr::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_void_ptr::Generate,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_void {
    pub base_CallHelper_void: CallHelper<()>,
    pub base_RawMachineAssembler: RawMachineAssembler,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

impl rt::Destroy for RawMachineAssemblerTester_void {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_void) { RawMachineAssemblerTester_void::dtor(this) }
}

pub static RawMachineAssemblerTester_void_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<(), RawMachineAssemblerTester_void>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<(), RawMachineAssemblerTester_void> {
        destroy: RawMachineAssemblerTester_void::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_void::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_void::Generate,
        _of: std::marker::PhantomData,
    },
},));

impl RawMachineAssemblerTester_bool {
    #[inline]
    pub unsafe fn ctor_MachineType_MachineType(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
    ) {
        CallHelper::<bool>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_45948(
            this as *mut CallHelper<bool>,
            isolate,
            CSignature::New_MachineType_MachineType(zone, MachineTypeForC_bool(), p, p_4)
                as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_MachineType(zone, MachineTypeForC_bool(), p, p_4)
                    as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_bool.vptr =
            &raw const RawMachineAssemblerTester_bool_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallHelper::<bool>::compiler_dtor_2eb12(this as *mut CallHelper<bool>); }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            let schedule = RawMachineAssembler::ExportForTest(&raw mut (*this).base_RawMachineAssembler);
            rt::local!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::ctor(
                info,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"testing".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                (*this).zone_,
                (*this).kind_,
                builtin::NoBuiltinId,
            );
            let _info = rt::guard(info);
            (*this).code_ = Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
                info,
                (*this).isolate_,
                RawMachineAssembler::call_descriptor(&raw const (*this).base_RawMachineAssembler),
                RawMachineAssembler::graph(&raw const (*this).base_RawMachineAssembler),
                &AssemblerOptions::Default_((*this).isolate_),
                schedule,
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }
}

impl RawMachineAssemblerTester_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<f64>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_6cee6(
            this as *mut CallHelper<f64>,
            isolate,
            CSignature::New(zone, MachineTypeForC_f64()) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New(zone, MachineTypeForC_f64()) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_f64.vptr =
            &raw const RawMachineAssemblerTester_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_0102(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
        p_8: MachineType,
        p_9: MachineType,
        p_10: MachineType,
        p_11: MachineType,
        p_12: MachineType,
    ) {
        CallHelper::<f64>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_6cee6(
            this as *mut CallHelper<f64>,
            isolate,
            CSignature::New_MachineType_0ce6(
                zone,
                MachineTypeForC_f64(),
                p,
                p_4,
                p_5,
                p_6,
                p_7,
                p_8,
                p_9,
                p_10,
                p_11,
                p_12,
            ) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_0ce6(
                    zone,
                    MachineTypeForC_f64(),
                    p,
                    p_4,
                    p_5,
                    p_6,
                    p_7,
                    p_8,
                    p_9,
                    p_10,
                    p_11,
                    p_12,
                ) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_f64.vptr =
            &raw const RawMachineAssemblerTester_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_6a6f(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
        p_8: MachineType,
        p_9: MachineType,
        p_10: MachineType,
        p_11: MachineType,
    ) {
        CallHelper::<f64>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_6cee6(
            this as *mut CallHelper<f64>,
            isolate,
            CSignature::New_MachineType_c7dc(zone, MachineTypeForC_f64(), p, p_4, p_5, p_6, p_7, p_8, p_9, p_10, p_11)
                as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_c7dc(
                    zone,
                    MachineTypeForC_f64(),
                    p,
                    p_4,
                    p_5,
                    p_6,
                    p_7,
                    p_8,
                    p_9,
                    p_10,
                    p_11,
                ) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_f64.vptr =
            &raw const RawMachineAssemblerTester_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_f578(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
        p_8: MachineType,
        p_9: MachineType,
        p_10: MachineType,
    ) {
        CallHelper::<f64>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_6cee6(
            this as *mut CallHelper<f64>,
            isolate,
            CSignature::New_MachineType_5d18(zone, MachineTypeForC_f64(), p, p_4, p_5, p_6, p_7, p_8, p_9, p_10)
                as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_5d18(zone, MachineTypeForC_f64(), p, p_4, p_5, p_6, p_7, p_8, p_9, p_10)
                    as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_f64.vptr =
            &raw const RawMachineAssemblerTester_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_MachineType(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
    ) {
        CallHelper::<f64>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_6cee6(
            this as *mut CallHelper<f64>,
            isolate,
            CSignature::New_MachineType_MachineType(zone, MachineTypeForC_f64(), p, p_4) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_MachineType(zone, MachineTypeForC_f64(), p, p_4)
                    as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_f64.vptr =
            &raw const RawMachineAssemblerTester_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) {
        CallHelper::<f64>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_6cee6(
            this as *mut CallHelper<f64>,
            isolate,
            CSignature::New_MachineType(zone, MachineTypeForC_f64(), p) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType(zone, MachineTypeForC_f64(), p) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_f64.vptr =
            &raw const RawMachineAssemblerTester_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallHelper::<f64>::compiler_dtor_f9afd(this as *mut CallHelper<f64>); }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            let schedule = RawMachineAssembler::ExportForTest(&raw mut (*this).base_RawMachineAssembler);
            rt::local!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::ctor(
                info,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"testing".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                (*this).zone_,
                (*this).kind_,
                builtin::NoBuiltinId,
            );
            let _info = rt::guard(info);
            (*this).code_ = Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
                info,
                (*this).isolate_,
                RawMachineAssembler::call_descriptor(&raw const (*this).base_RawMachineAssembler),
                RawMachineAssembler::graph(&raw const (*this).base_RawMachineAssembler),
                &AssemblerOptions::Default_((*this).isolate_),
                schedule,
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }
}

impl RawMachineAssemblerTester_i32_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<*mut i32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_383ca(
            this as *mut CallHelper<*mut i32>,
            isolate,
            CSignature::New(zone, MachineTypeForC_i32_ptr()) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New(zone, MachineTypeForC_i32_ptr()) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_i32_ptr.vptr =
            &raw const RawMachineAssemblerTester_i32_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallHelper::<*mut i32>::compiler_dtor_eda1f(this as *mut CallHelper<*mut i32>);
    }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            let schedule = RawMachineAssembler::ExportForTest(&raw mut (*this).base_RawMachineAssembler);
            rt::local!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::ctor(
                info,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"testing".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                (*this).zone_,
                (*this).kind_,
                builtin::NoBuiltinId,
            );
            let _info = rt::guard(info);
            (*this).code_ = Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
                info,
                (*this).isolate_,
                RawMachineAssembler::call_descriptor(&raw const (*this).base_RawMachineAssembler),
                RawMachineAssembler::graph(&raw const (*this).base_RawMachineAssembler),
                &AssemblerOptions::Default_((*this).isolate_),
                schedule,
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }
}

impl RawMachineAssemblerTester_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<i32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_5db6a(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::New(zone, MachineTypeForC_i32()) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New(zone, MachineTypeForC_i32()) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_94bb(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
    ) {
        CallHelper::<i32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_5db6a(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::New_MachineType_d3fb(zone, MachineTypeForC_i32(), p, p_4, p_5, p_6, p_7)
                as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_d3fb(zone, MachineTypeForC_i32(), p, p_4, p_5, p_6, p_7)
                    as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_d1fb(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        CallHelper::<i32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_5db6a(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::New_MachineType_0b6e(zone, MachineTypeForC_i32(), p, p_4, p_5, p_6)
                as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_0b6e(zone, MachineTypeForC_i32(), p, p_4, p_5, p_6)
                    as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_cf37(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
    ) {
        CallHelper::<i32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_5db6a(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::New_MachineType_26aa(zone, MachineTypeForC_i32(), p, p_4, p_5) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_26aa(zone, MachineTypeForC_i32(), p, p_4, p_5)
                    as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_MachineType(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
    ) {
        CallHelper::<i32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_5db6a(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::New_MachineType_MachineType(zone, MachineTypeForC_i32(), p, p_4) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_MachineType(zone, MachineTypeForC_i32(), p, p_4)
                    as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) {
        CallHelper::<i32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_5db6a(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::New_MachineType(zone, MachineTypeForC_i32(), p) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType(zone, MachineTypeForC_i32(), p) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallHelper::<i32>::compiler_dtor_3c644(this as *mut CallHelper<i32>); }

    #[inline]
    pub unsafe fn GenerateCode(this: *mut Self) {
        ((**(this as *const *const RawMachineAssemblerTester_vtable<i32, Self>)).Generate)(this);
    }

    #[inline]
    pub unsafe fn GetCode(this: *mut Self) -> DirectHandle<Code> {
        ((**(this as *const *const RawMachineAssemblerTester_vtable<i32, Self>)).Generate)(this);
        DirectHandle::<Code>::internal_new_T_674_f08ef((*this).code_.ToHandleChecked())
    }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            let schedule = RawMachineAssembler::ExportForTest(&raw mut (*this).base_RawMachineAssembler);
            rt::local!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::ctor(
                info,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"testing".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                (*this).zone_,
                (*this).kind_,
                builtin::NoBuiltinId,
            );
            let _info = rt::guard(info);
            (*this).code_ = Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
                info,
                (*this).isolate_,
                RawMachineAssembler::call_descriptor(&raw const (*this).base_RawMachineAssembler),
                RawMachineAssembler::graph(&raw const (*this).base_RawMachineAssembler),
                &AssemblerOptions::Default_((*this).isolate_),
                schedule,
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }
}

impl RawMachineAssemblerTester_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<isize>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_0cb56(
            this as *mut CallHelper<isize>,
            isolate,
            CSignature::New(zone, MachineTypeForC_isize()) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New(zone, MachineTypeForC_isize()) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_isize.vptr =
            &raw const RawMachineAssemblerTester_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_e840(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
        p_8: MachineType,
        p_9: MachineType,
        p_10: MachineType,
        p_11: MachineType,
        p_12: MachineType,
        p_13: MachineType,
        p_14: MachineType,
        p_15: MachineType,
        p_16: MachineType,
        p_17: MachineType,
        p_18: MachineType,
        p_19: MachineType,
        p_20: MachineType,
        p_21: MachineType,
        p_22: MachineType,
    ) {
        CallHelper::<isize>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_0cb56(
            this as *mut CallHelper<isize>,
            isolate,
            CSignature::New_MachineType_ce6c(
                zone,
                MachineTypeForC_isize(),
                p,
                p_4,
                p_5,
                p_6,
                p_7,
                p_8,
                p_9,
                p_10,
                p_11,
                p_12,
                p_13,
                p_14,
                p_15,
                p_16,
                p_17,
                p_18,
                p_19,
                p_20,
                p_21,
                p_22,
            ) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_ce6c(
                    zone,
                    MachineTypeForC_isize(),
                    p,
                    p_4,
                    p_5,
                    p_6,
                    p_7,
                    p_8,
                    p_9,
                    p_10,
                    p_11,
                    p_12,
                    p_13,
                    p_14,
                    p_15,
                    p_16,
                    p_17,
                    p_18,
                    p_19,
                    p_20,
                    p_21,
                    p_22,
                ) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_isize.vptr =
            &raw const RawMachineAssemblerTester_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_4bf4(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
        p_8: MachineType,
        p_9: MachineType,
        p_10: MachineType,
        p_11: MachineType,
        p_12: MachineType,
        p_13: MachineType,
    ) {
        CallHelper::<isize>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_0cb56(
            this as *mut CallHelper<isize>,
            isolate,
            CSignature::New_MachineType_1165(
                zone,
                MachineTypeForC_isize(),
                p,
                p_4,
                p_5,
                p_6,
                p_7,
                p_8,
                p_9,
                p_10,
                p_11,
                p_12,
                p_13,
            ) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_1165(
                    zone,
                    MachineTypeForC_isize(),
                    p,
                    p_4,
                    p_5,
                    p_6,
                    p_7,
                    p_8,
                    p_9,
                    p_10,
                    p_11,
                    p_12,
                    p_13,
                ) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_isize.vptr =
            &raw const RawMachineAssemblerTester_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_26d0(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
        p_8: MachineType,
        p_9: MachineType,
        p_10: MachineType,
        p_11: MachineType,
        p_12: MachineType,
    ) {
        CallHelper::<isize>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_0cb56(
            this as *mut CallHelper<isize>,
            isolate,
            CSignature::New_MachineType_0ce6(
                zone,
                MachineTypeForC_isize(),
                p,
                p_4,
                p_5,
                p_6,
                p_7,
                p_8,
                p_9,
                p_10,
                p_11,
                p_12,
            ) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_0ce6(
                    zone,
                    MachineTypeForC_isize(),
                    p,
                    p_4,
                    p_5,
                    p_6,
                    p_7,
                    p_8,
                    p_9,
                    p_10,
                    p_11,
                    p_12,
                ) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_isize.vptr =
            &raw const RawMachineAssemblerTester_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_241b(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
    ) {
        CallHelper::<isize>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_0cb56(
            this as *mut CallHelper<isize>,
            isolate,
            CSignature::New_MachineType_26aa(zone, MachineTypeForC_isize(), p, p_4, p_5) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_26aa(zone, MachineTypeForC_isize(), p, p_4, p_5)
                    as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_isize.vptr =
            &raw const RawMachineAssemblerTester_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_MachineType(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
    ) {
        CallHelper::<isize>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_0cb56(
            this as *mut CallHelper<isize>,
            isolate,
            CSignature::New_MachineType_MachineType(zone, MachineTypeForC_isize(), p, p_4)
                as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_MachineType(zone, MachineTypeForC_isize(), p, p_4)
                    as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_isize.vptr =
            &raw const RawMachineAssemblerTester_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) {
        CallHelper::<isize>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_0cb56(
            this as *mut CallHelper<isize>,
            isolate,
            CSignature::New_MachineType(zone, MachineTypeForC_isize(), p) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType(zone, MachineTypeForC_isize(), p) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_isize.vptr =
            &raw const RawMachineAssemblerTester_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallHelper::<isize>::compiler_dtor_a7008(this as *mut CallHelper<isize>); }

    #[inline]
    pub unsafe fn GenerateCode(this: *mut Self) { Self::Generate(this); }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            let schedule = RawMachineAssembler::ExportForTest(&raw mut (*this).base_RawMachineAssembler);
            rt::local!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::ctor(
                info,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"testing".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                (*this).zone_,
                (*this).kind_,
                builtin::NoBuiltinId,
            );
            let _info = rt::guard(info);
            (*this).code_ = Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
                info,
                (*this).isolate_,
                RawMachineAssembler::call_descriptor(&raw const (*this).base_RawMachineAssembler),
                RawMachineAssembler::graph(&raw const (*this).base_RawMachineAssembler),
                &AssemblerOptions::Default_((*this).isolate_),
                schedule,
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }
}

impl RawMachineAssemblerTester_i16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<i16>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_6bf40(
            this as *mut CallHelper<i16>,
            isolate,
            CSignature::New(zone, MachineTypeForC_i16()) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New(zone, MachineTypeForC_i16()) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_i16.vptr =
            &raw const RawMachineAssemblerTester_i16_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallHelper::<i16>::compiler_dtor_9a3cd(this as *mut CallHelper<i16>); }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            let schedule = RawMachineAssembler::ExportForTest(&raw mut (*this).base_RawMachineAssembler);
            rt::local!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::ctor(
                info,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"testing".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                (*this).zone_,
                (*this).kind_,
                builtin::NoBuiltinId,
            );
            let _info = rt::guard(info);
            (*this).code_ = Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
                info,
                (*this).isolate_,
                RawMachineAssembler::call_descriptor(&raw const (*this).base_RawMachineAssembler),
                RawMachineAssembler::graph(&raw const (*this).base_RawMachineAssembler),
                &AssemblerOptions::Default_((*this).isolate_),
                schedule,
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }
}

impl RawMachineAssemblerTester_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<i8>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_030d8(
            this as *mut CallHelper<i8>,
            isolate,
            CSignature::New(zone, MachineTypeForC_i8()) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New(zone, MachineTypeForC_i8()) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_i8.vptr = &raw const RawMachineAssemblerTester_i8_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallHelper::<i8>::compiler_dtor_b2c76(this as *mut CallHelper<i8>); }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            let schedule = RawMachineAssembler::ExportForTest(&raw mut (*this).base_RawMachineAssembler);
            rt::local!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::ctor(
                info,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"testing".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                (*this).zone_,
                (*this).kind_,
                builtin::NoBuiltinId,
            );
            let _info = rt::guard(info);
            (*this).code_ = Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
                info,
                (*this).isolate_,
                RawMachineAssembler::call_descriptor(&raw const (*this).base_RawMachineAssembler),
                RawMachineAssembler::graph(&raw const (*this).base_RawMachineAssembler),
                &AssemblerOptions::Default_((*this).isolate_),
                schedule,
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }
}

impl RawMachineAssemblerTester_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<u8>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_fff0a(
            this as *mut CallHelper<u8>,
            isolate,
            CSignature::New(zone, MachineTypeForC_u8()) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New(zone, MachineTypeForC_u8()) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_u8.vptr = &raw const RawMachineAssemblerTester_u8_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallHelper::<u8>::compiler_dtor_cd7cd(this as *mut CallHelper<u8>); }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            let schedule = RawMachineAssembler::ExportForTest(&raw mut (*this).base_RawMachineAssembler);
            rt::local!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::ctor(
                info,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"testing".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                (*this).zone_,
                (*this).kind_,
                builtin::NoBuiltinId,
            );
            let _info = rt::guard(info);
            (*this).code_ = Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
                info,
                (*this).isolate_,
                RawMachineAssembler::call_descriptor(&raw const (*this).base_RawMachineAssembler),
                RawMachineAssembler::graph(&raw const (*this).base_RawMachineAssembler),
                &AssemblerOptions::Default_((*this).isolate_),
                schedule,
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }
}

impl RawMachineAssemblerTester_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<u32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_237af(
            this as *mut CallHelper<u32>,
            isolate,
            CSignature::New(zone, MachineTypeForC_u32()) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New(zone, MachineTypeForC_u32()) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_u32.vptr =
            &raw const RawMachineAssemblerTester_u32_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_f107(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
    ) {
        CallHelper::<u32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_237af(
            this as *mut CallHelper<u32>,
            isolate,
            CSignature::New_MachineType_26aa(zone, MachineTypeForC_u32(), p, p_4, p_5) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_26aa(zone, MachineTypeForC_u32(), p, p_4, p_5)
                    as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_u32.vptr =
            &raw const RawMachineAssemblerTester_u32_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) {
        CallHelper::<u32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_237af(
            this as *mut CallHelper<u32>,
            isolate,
            CSignature::New_MachineType(zone, MachineTypeForC_u32(), p) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType(zone, MachineTypeForC_u32(), p) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_u32.vptr =
            &raw const RawMachineAssemblerTester_u32_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallHelper::<u32>::compiler_dtor_2f990(this as *mut CallHelper<u32>); }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            let schedule = RawMachineAssembler::ExportForTest(&raw mut (*this).base_RawMachineAssembler);
            rt::local!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::ctor(
                info,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"testing".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                (*this).zone_,
                (*this).kind_,
                builtin::NoBuiltinId,
            );
            let _info = rt::guard(info);
            (*this).code_ = Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
                info,
                (*this).isolate_,
                RawMachineAssembler::call_descriptor(&raw const (*this).base_RawMachineAssembler),
                RawMachineAssembler::graph(&raw const (*this).base_RawMachineAssembler),
                &AssemblerOptions::Default_((*this).isolate_),
                schedule,
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }
}

impl RawMachineAssemblerTester_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<usize>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_03307(
            this as *mut CallHelper<usize>,
            isolate,
            CSignature::New(zone, MachineTypeForC_usize()) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New(zone, MachineTypeForC_usize()) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_usize.vptr =
            &raw const RawMachineAssemblerTester_usize_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) {
        CallHelper::<usize>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_03307(
            this as *mut CallHelper<usize>,
            isolate,
            CSignature::New_MachineType(zone, MachineTypeForC_usize(), p) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType(zone, MachineTypeForC_usize(), p) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_usize.vptr =
            &raw const RawMachineAssemblerTester_usize_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallHelper::<usize>::compiler_dtor_35814(this as *mut CallHelper<usize>); }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            let schedule = RawMachineAssembler::ExportForTest(&raw mut (*this).base_RawMachineAssembler);
            rt::local!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::ctor(
                info,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"testing".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                (*this).zone_,
                (*this).kind_,
                builtin::NoBuiltinId,
            );
            let _info = rt::guard(info);
            (*this).code_ = Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
                info,
                (*this).isolate_,
                RawMachineAssembler::call_descriptor(&raw const (*this).base_RawMachineAssembler),
                RawMachineAssembler::graph(&raw const (*this).base_RawMachineAssembler),
                &AssemblerOptions::Default_((*this).isolate_),
                schedule,
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }
}

impl RawMachineAssemblerTester_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<u16>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_34097(
            this as *mut CallHelper<u16>,
            isolate,
            CSignature::New(zone, MachineTypeForC_u16()) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New(zone, MachineTypeForC_u16()) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_u16.vptr =
            &raw const RawMachineAssemblerTester_u16_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallHelper::<u16>::compiler_dtor_66864(this as *mut CallHelper<u16>); }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            let schedule = RawMachineAssembler::ExportForTest(&raw mut (*this).base_RawMachineAssembler);
            rt::local!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::ctor(
                info,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"testing".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                (*this).zone_,
                (*this).kind_,
                builtin::NoBuiltinId,
            );
            let _info = rt::guard(info);
            (*this).code_ = Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
                info,
                (*this).isolate_,
                RawMachineAssembler::call_descriptor(&raw const (*this).base_RawMachineAssembler),
                RawMachineAssembler::graph(&raw const (*this).base_RawMachineAssembler),
                &AssemblerOptions::Default_((*this).isolate_),
                schedule,
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }
}

impl RawMachineAssemblerTester_Tagged_Object {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<Tagged_Object>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_1a2cf(
            this as *mut CallHelper<Tagged_Object>,
            isolate,
            CSignature::New(zone, MachineTypeForC()) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New(zone, MachineTypeForC()) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_Tagged_Object.vptr =
            &raw const RawMachineAssemblerTester_Tagged_Object_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) {
        CallHelper::<Tagged_Object>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_1a2cf(
            this as *mut CallHelper<Tagged_Object>,
            isolate,
            CSignature::New_MachineType(zone, MachineTypeForC(), p) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType(zone, MachineTypeForC(), p) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_Tagged_Object.vptr =
            &raw const RawMachineAssemblerTester_Tagged_Object_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallHelper::<Tagged_Object>::compiler_dtor_2b1e6(this as *mut CallHelper<Tagged_Object>);
    }

    #[inline]
    pub unsafe fn CheckNumber(this: *mut Self, expected: f64, number: Tagged_Object) {
        rt::check!(
            Object::SameValue(
                FactoryBase::<Factory>::NewNumber::<0>(
                    Isolate::factory(RawMachineAssembler::isolate(&raw const (*this).base_RawMachineAssembler))
                        as *mut FactoryBase<Factory>,
                    expected
                )
                .internal_op_deref_const_fd519()
                .base,
                number
            ),
            V8_Fatal,
            c"Object::SameValue(*this->isolate()->factory()->NewNumber(expected), number)"
        );
    }

    #[inline]
    pub unsafe fn CheckString(this: *mut Self, expected: *const i8, string: Tagged_Object) {
        rt::check!(
            Object::SameValue(
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::InternalizeUtf8String(
                        Isolate::factory(RawMachineAssembler::isolate(&raw const (*this).base_RawMachineAssembler)),
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(expected)
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base
                ),
                string
            ),
            V8_Fatal,
            c"Object::SameValue( *this->isolate()->factory()->InternalizeUtf8String(expected), string)"
        );
    }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            let schedule = RawMachineAssembler::ExportForTest(&raw mut (*this).base_RawMachineAssembler);
            rt::local!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::ctor(
                info,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"testing".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                (*this).zone_,
                (*this).kind_,
                builtin::NoBuiltinId,
            );
            let _info = rt::guard(info);
            (*this).code_ = Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
                info,
                (*this).isolate_,
                RawMachineAssembler::call_descriptor(&raw const (*this).base_RawMachineAssembler),
                RawMachineAssembler::graph(&raw const (*this).base_RawMachineAssembler),
                &AssemblerOptions::Default_((*this).isolate_),
                schedule,
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }
}

impl RawMachineAssemblerTester_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<*mut rt::c_void>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_f359a(
            this as *mut CallHelper<*mut rt::c_void>,
            isolate,
            CSignature::New(zone, MachineTypeForC_void_ptr()) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New(zone, MachineTypeForC_void_ptr()) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_void_ptr.vptr =
            &raw const RawMachineAssemblerTester_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallHelper::<*mut rt::c_void>::compiler_dtor_bd6f3(this as *mut CallHelper<*mut rt::c_void>);
    }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            let schedule = RawMachineAssembler::ExportForTest(&raw mut (*this).base_RawMachineAssembler);
            rt::local!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::ctor(
                info,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"testing".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                (*this).zone_,
                (*this).kind_,
                builtin::NoBuiltinId,
            );
            let _info = rt::guard(info);
            (*this).code_ = Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
                info,
                (*this).isolate_,
                RawMachineAssembler::call_descriptor(&raw const (*this).base_RawMachineAssembler),
                RawMachineAssembler::graph(&raw const (*this).base_RawMachineAssembler),
                &AssemblerOptions::Default_((*this).isolate_),
                schedule,
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }
}

impl RawMachineAssemblerTester_void {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<()>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_ddd10(
            this as *mut CallHelper<()>,
            isolate,
            CSignature::New(zone, MachineTypeForC_void()) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New(zone, MachineTypeForC_void()) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_void.vptr =
            &raw const RawMachineAssemblerTester_void_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_2a60(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        CallHelper::<()>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_ddd10(
            this as *mut CallHelper<()>,
            isolate,
            CSignature::New_MachineType_0b6e(zone, MachineTypeForC_void(), p, p_4, p_5, p_6)
                as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_0b6e(zone, MachineTypeForC_void(), p, p_4, p_5, p_6)
                    as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_void.vptr =
            &raw const RawMachineAssemblerTester_void_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_4a89(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
    ) {
        CallHelper::<()>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_ddd10(
            this as *mut CallHelper<()>,
            isolate,
            CSignature::New_MachineType_26aa(zone, MachineTypeForC_void(), p, p_4, p_5) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_26aa(zone, MachineTypeForC_void(), p, p_4, p_5)
                    as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_void.vptr =
            &raw const RawMachineAssemblerTester_void_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType_MachineType(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
    ) {
        CallHelper::<()>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_ddd10(
            this as *mut CallHelper<()>,
            isolate,
            CSignature::New_MachineType_MachineType(zone, MachineTypeForC_void(), p, p_4)
                as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType_MachineType(zone, MachineTypeForC_void(), p, p_4)
                    as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_void.vptr =
            &raw const RawMachineAssemblerTester_void_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn ctor_MachineType(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) {
        CallHelper::<()>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_ddd10(
            this as *mut CallHelper<()>,
            isolate,
            CSignature::New_MachineType(zone, MachineTypeForC_void(), p) as *mut Signature<MachineType>,
        );
        RawMachineAssembler::ctor(
            &raw mut (*this).base_RawMachineAssembler,
            isolate,
            Zone::New_TFGraph(zone, zone),
            Linkage::GetSimplifiedCDescriptor(
                zone,
                CSignature::New_MachineType(zone, MachineTypeForC_void(), p) as *const Signature<MachineType>,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).base_CallHelper_void.vptr =
            &raw const RawMachineAssemblerTester_void_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallHelper::<()>::compiler_dtor_86550(this as *mut CallHelper<()>); }

    #[inline]
    pub unsafe fn GenerateCode(this: *mut Self) {
        ((**(this as *const *const RawMachineAssemblerTester_vtable<(), Self>)).Generate)(this);
    }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            let schedule = RawMachineAssembler::ExportForTest(&raw mut (*this).base_RawMachineAssembler);
            rt::local!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::ctor(
                info,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"testing".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                (*this).zone_,
                (*this).kind_,
                builtin::NoBuiltinId,
            );
            let _info = rt::guard(info);
            (*this).code_ = Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
                info,
                (*this).isolate_,
                RawMachineAssembler::call_descriptor(&raw const (*this).base_RawMachineAssembler),
                RawMachineAssembler::graph(&raw const (*this).base_RawMachineAssembler),
                &AssemblerOptions::Default_((*this).isolate_),
                schedule,
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedRawMachineAssemblerTester<ReturnType> {
    pub base: RawMachineAssemblerTester_i32,
    pub test_graph_signature_: *mut CSignature,
    pub parameter_nodes_: [*mut Node; 4],
    pub return_parameter_index_: u32,
    pub _of: std::marker::PhantomData<ReturnType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedRawMachineAssemblerTester_vtable<ReturnType> {
    pub destroy: unsafe fn(*mut BufferedRawMachineAssemblerTester<ReturnType>),
    pub delete: unsafe fn(*mut BufferedRawMachineAssemblerTester<ReturnType>),
    pub Generate: unsafe fn(*mut BufferedRawMachineAssemblerTester<ReturnType>) -> usize,
    pub _of: std::marker::PhantomData<ReturnType>,
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<f64>) {
        BufferedRawMachineAssemblerTester::<f64>::compiler_dtor_3de81(this)
    }
}

pub static BufferedRawMachineAssemblerTester_f64_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<f64> {
        destroy: BufferedRawMachineAssemblerTester::<f64>::compiler_dtor_3de81,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<f64>::compiler_dtor_3de81(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<f64>::compiler_Generate_9593b,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<f64> {
    #[inline]
    pub unsafe fn compiler_dtor_3de81(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_Zone_ptr_106_a2357(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
        );
        (*this).return_parameter_index_ = 0;
        let mut p_arr =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_8103f::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor_MachineType_ed22(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_94bb(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_0b6e(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
            p_4,
            p_5,
            p_6,
        );
        (*this).return_parameter_index_ = 4;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 4> { __elems_: [p, p_4, p_5, p_6] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor_MachineType_0c91(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_d1fb(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_26aa(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
            p_4,
            p_5,
        );
        (*this).return_parameter_index_ = 3;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 3> { __elems_: [p, p_4, p_5] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_MachineType_MachineType_Isolate_ptr_Zone_ptr_MachineType_MachineType_10_66f81(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_cf37(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_MachineType(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
            p_4,
        );
        (*this).return_parameter_index_ = 2;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 2> { __elems_: [p, p_4] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_edc2a(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
        );
        (*this).return_parameter_index_ = 1;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 1> { __elems_: [p] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_Generate_9593b(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    /// The BufferedRawMachineAssemblerTester adds a Store node to the IR graph
    /// to store the graph's return value in memory. The memory address for the
    /// Store node is provided as a parameter. By storing the return value in
    /// memory it is possible to return 64 bit values.
    #[inline]
    pub unsafe fn compiler_Return_Node_ptr_06f15(this: *mut Self, input: *mut Node) {
        if MachineTypeForC_f64().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        } else {
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineTypeForC_f64().representation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        }
        RawMachineAssembler::Return(
            &raw mut (*this).base.base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*this).base.base_RawMachineAssembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn compiler_Call_155_4dfb6(this: *mut Self) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_27_b67b6(
            this as *mut CallHelper<i32>,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_f64_f64_f64(this: *mut Self, mut p: f64, mut p_2: f64, mut p_3: f64) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams_f64_f64_f64((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_903b(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_f64_f64(this: *mut Self, mut p: f64, mut p_2: f64) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams_f64_f64((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_27_baacb(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_f64_i32(this: *mut Self, mut p: f64, mut p_2: i32) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams_f64_i32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_27_baacb(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_f64_u32(this: *mut Self, mut p: f64, mut p_2: u32) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams_f64_u32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_27_baacb(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_f64_f64_155_96ce5(this: *mut Self, mut p: f64) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams_f64((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_f32_f32_155_bd6ee(this: *mut Self, mut p: f32) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams_f32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_i32_i32_155_deb02(this: *mut Self, mut p: i32) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams_i32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_isize_isize_isize_isize_155_ecd90(
        this: *mut Self,
        mut p: isize,
        mut p_2: isize,
    ) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams_isize_isize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_27_baacb(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_isize_isize_155_2b687(this: *mut Self, mut p: isize) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams_isize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_u32_u32_f64_f64(this: *mut Self, mut p: u32, mut p_2: u32, mut p_3: f64, mut p_4: f64) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams_u32_u32_f64_f64((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_u32_u32_155_b107f(this: *mut Self, mut p: u32) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams_u32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_usize_usize_f64_f64(
        this: *mut Self,
        mut p: usize,
        mut p_2: usize,
        mut p_3: f64,
        mut p_4: f64,
    ) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams_usize_usize_f64_f64((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_usize_usize_155_a84a6(this: *mut Self, mut p: usize) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams_usize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<f32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<f32>) {
        BufferedRawMachineAssemblerTester::<f32>::compiler_dtor_2a4f1(this)
    }
}

pub static BufferedRawMachineAssemblerTester_f32_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<f32> {
        destroy: BufferedRawMachineAssemblerTester::<f32>::compiler_dtor_2a4f1,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<f32>::compiler_dtor_2a4f1(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<f32>::compiler_Generate_338e1,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<f32> {
    #[inline]
    pub unsafe fn compiler_dtor_2a4f1(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_Zone_ptr_106_996fe(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_f32_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
        );
        (*this).return_parameter_index_ = 0;
        let mut p_arr =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_8103f::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor_MachineType_223c(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_94bb(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_f32_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_0b6e(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
            p_4,
            p_5,
            p_6,
        );
        (*this).return_parameter_index_ = 4;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 4> { __elems_: [p, p_4, p_5, p_6] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_MachineType_MachineType_Isolate_ptr_Zone_ptr_MachineType_MachineType_10_4c241(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_cf37(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_f32_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_MachineType(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
            p_4,
        );
        (*this).return_parameter_index_ = 2;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 2> { __elems_: [p, p_4] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_4a6a2(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_f32_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
        );
        (*this).return_parameter_index_ = 1;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 1> { __elems_: [p] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_Generate_338e1(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn compiler_Return_Node_ptr_eca1a(this: *mut Self, input: *mut Node) {
        if MachineTypeForC_f32().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        } else {
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineTypeForC_f32().representation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        }
        RawMachineAssembler::Return(
            &raw mut (*this).base.base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*this).base.base_RawMachineAssembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn compiler_Call_155_a9c1d(this: *mut Self) -> f32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f32;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        CSignature::VerifyParams((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_27_b67b6(
            this as *mut CallHelper<i32>,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_f64_f64_155_98fa9(this: *mut Self, mut p: f64) -> f32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f32;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        CSignature::VerifyParams_f64((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_f32_f32(this: *mut Self, mut p: f32, mut p_2: f32) -> f32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f32;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        CSignature::VerifyParams_f32_f32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_27_baacb(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_f32_f32_155_2647c(this: *mut Self, mut p: f32) -> f32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f32;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        CSignature::VerifyParams_f32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_i32_i32_i32_i32_155_b06bb(this: *mut Self, mut p: i32, mut p_2: i32) -> f32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f32;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        CSignature::VerifyParams_i32_i32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_27_baacb(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_i32_i32_155_9c7a6(this: *mut Self, mut p: i32) -> f32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f32;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        CSignature::VerifyParams_i32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_isize_isize_155_9e5f2(this: *mut Self, mut p: isize) -> f32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f32;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        CSignature::VerifyParams_isize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_u32_u32_f32_f32(this: *mut Self, mut p: u32, mut p_2: u32, mut p_3: f32, mut p_4: f32) -> f32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f32;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        CSignature::VerifyParams_u32_u32_f32_f32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_u32_u32_155_f048b(this: *mut Self, mut p: u32) -> f32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f32;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        CSignature::VerifyParams_u32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_usize_usize_f32_f32(
        this: *mut Self,
        mut p: usize,
        mut p_2: usize,
        mut p_3: f32,
        mut p_4: f32,
    ) -> f32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f32;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        CSignature::VerifyParams_usize_usize_f32_f32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_usize_usize_155_a5d3c(this: *mut Self, mut p: usize) -> f32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f32;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        CSignature::VerifyParams_usize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<i32>) {
        BufferedRawMachineAssemblerTester::<i32>::compiler_dtor_6265d(this)
    }
}

pub static BufferedRawMachineAssemblerTester_i32_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<i32> {
        destroy: BufferedRawMachineAssemblerTester::<i32>::compiler_dtor_6265d,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<i32>::compiler_dtor_6265d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<i32>::compiler_Generate_de670,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<i32> {
    #[inline]
    pub unsafe fn compiler_dtor_6265d(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_Zone_ptr_106_96faa(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
        );
        (*this).return_parameter_index_ = 0;
        let mut p_arr =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_8103f::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor_MachineType_57a0(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_d1fb(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_26aa(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
            p_4,
            p_5,
        );
        (*this).return_parameter_index_ = 3;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 3> { __elems_: [p, p_4, p_5] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_MachineType_MachineType_Isolate_ptr_Zone_ptr_MachineType_MachineType_10_5893a(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_cf37(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_MachineType(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
            p_4,
        );
        (*this).return_parameter_index_ = 2;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 2> { __elems_: [p, p_4] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
        );
        (*this).return_parameter_index_ = 1;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 1> { __elems_: [p] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_Generate_de670(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn compiler_Return_Node_ptr_489d4(this: *mut Self, input: *mut Node) {
        if MachineTypeForC_i32().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        } else {
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineTypeForC_i32().representation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        }
        RawMachineAssembler::Return(
            &raw mut (*this).base.base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*this).base.base_RawMachineAssembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn compiler_Call_155_80c42(this: *mut Self) -> i32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: i32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        CSignature::VerifyParams((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_27_b67b6(
            this as *mut CallHelper<i32>,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_f64_f64_155_52081(this: *mut Self, mut p: f64) -> i32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: i32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        CSignature::VerifyParams_f64((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_f32_f32_155_09eba(this: *mut Self, mut p: f32) -> i32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: i32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        CSignature::VerifyParams_f32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_i32_i32_i32(this: *mut Self, mut p: i32, mut p_2: i32, mut p_3: i32) -> i32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: i32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        CSignature::VerifyParams_i32_i32_i32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_903b(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_i32_i32_i32_i32_155_97ea6(this: *mut Self, mut p: i32, mut p_2: i32) -> i32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: i32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        CSignature::VerifyParams_i32_i32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_27_baacb(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_i32_i32_155_bf5a2(this: *mut Self, mut p: i32) -> i32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: i32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        CSignature::VerifyParams_i32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_i16(this: *mut Self, mut p: i16) -> i32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: i32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        CSignature::VerifyParams_i16((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_i8(this: *mut Self, mut p: i8) -> i32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: i32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        CSignature::VerifyParams_i8((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_u8(this: *mut Self, mut p: u8) -> i32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: i32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        CSignature::VerifyParams_u8((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_u32_u32_155_72a04(this: *mut Self, mut p: u32) -> i32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: i32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        CSignature::VerifyParams_u32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_usize_usize_155_f4270(this: *mut Self, mut p: usize) -> i32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: i32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        CSignature::VerifyParams_usize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_u16(this: *mut Self, mut p: u16) -> i32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: i32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        CSignature::VerifyParams_u16((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<isize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<isize>) {
        BufferedRawMachineAssemblerTester::<isize>::compiler_dtor_35c40(this)
    }
}

pub static BufferedRawMachineAssemblerTester_isize_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<isize> {
        destroy: BufferedRawMachineAssemblerTester::<isize>::compiler_dtor_35c40,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<isize>::compiler_dtor_35c40(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<isize>::compiler_Generate_f6f75,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<isize> {
    #[inline]
    pub unsafe fn compiler_dtor_35c40(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_Zone_ptr_106_bb630(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
        );
        (*this).return_parameter_index_ = 0;
        let mut p_arr =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_8103f::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor_MachineType_a707(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_94bb(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_0b6e(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
            p_4,
            p_5,
            p_6,
        );
        (*this).return_parameter_index_ = 4;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 4> { __elems_: [p, p_4, p_5, p_6] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor_MachineType_f7ca(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_d1fb(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_26aa(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
            p_4,
            p_5,
        );
        (*this).return_parameter_index_ = 3;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 3> { __elems_: [p, p_4, p_5] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_MachineType_MachineType_Isolate_ptr_Zone_ptr_MachineType_MachineType_10_55c70(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_cf37(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_MachineType(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
            p_4,
        );
        (*this).return_parameter_index_ = 2;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 2> { __elems_: [p, p_4] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_2fd95(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
        );
        (*this).return_parameter_index_ = 1;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 1> { __elems_: [p] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_Generate_f6f75(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn compiler_Return_Node_ptr_c3d1a(this: *mut Self, input: *mut Node) {
        if MachineTypeForC_isize().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        } else {
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineTypeForC_isize().representation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        }
        RawMachineAssembler::Return(
            &raw mut (*this).base.base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*this).base.base_RawMachineAssembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn compiler_Call_155_93894(this: *mut Self) -> isize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: isize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        CSignature::VerifyParams((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_27_b67b6(
            this as *mut CallHelper<i32>,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_f64_f64_155_c9da0(this: *mut Self, mut p: f64) -> isize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: isize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        CSignature::VerifyParams_f64((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_f32_f32_155_3adf8(this: *mut Self, mut p: f32) -> isize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: isize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        CSignature::VerifyParams_f32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_isize_i32(this: *mut Self, mut p: isize, mut p_2: i32) -> isize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: isize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        CSignature::VerifyParams_isize_i32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_27_baacb(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_isize_isize_f32(this: *mut Self, mut p: isize, mut p_2: isize, mut p_3: f32) -> isize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: isize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        CSignature::VerifyParams_isize_isize_f32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_903b(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_isize_isize_i32(this: *mut Self, mut p: isize, mut p_2: isize, mut p_3: i32) -> isize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: isize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        CSignature::VerifyParams_isize_isize_i32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_903b(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_isize_isize_isize_isize(
        this: *mut Self,
        mut p: isize,
        mut p_2: isize,
        mut p_3: isize,
        mut p_4: isize,
    ) -> isize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: isize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        CSignature::VerifyParams_isize_isize_isize_isize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_isize_isize_isize(this: *mut Self, mut p: isize, mut p_2: isize, mut p_3: isize) -> isize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: isize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        CSignature::VerifyParams_isize_isize_isize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_903b(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_isize_isize_isize_isize_155_3e8c9(
        this: *mut Self,
        mut p: isize,
        mut p_2: isize,
    ) -> isize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: isize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        CSignature::VerifyParams_isize_isize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_27_baacb(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_isize_isize_155_2c1b3(this: *mut Self, mut p: isize) -> isize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: isize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        CSignature::VerifyParams_isize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<i16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<i16>) {
        BufferedRawMachineAssemblerTester::<i16>::compiler_dtor_c3668(this)
    }
}

pub static BufferedRawMachineAssemblerTester_i16_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<i16> {
        destroy: BufferedRawMachineAssemblerTester::<i16>::compiler_dtor_c3668,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<i16>::compiler_dtor_c3668(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<i16>::compiler_Generate_094e0,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<i16> {
    #[inline]
    pub unsafe fn compiler_dtor_c3668(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_Zone_ptr_106_449d9(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_i16_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
        );
        (*this).return_parameter_index_ = 0;
        let mut p_arr =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_8103f::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_Generate_094e0(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn compiler_Return_Node_ptr_f5e77(this: *mut Self, input: *mut Node) {
        if MachineTypeForC_i16().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        } else {
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineTypeForC_i16().representation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        }
        RawMachineAssembler::Return(
            &raw mut (*this).base.base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*this).base.base_RawMachineAssembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn compiler_Call_155_00051(this: *mut Self) -> i16 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: i16 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i16>());
        CSignature::VerifyParams((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_27_b67b6(
            this as *mut CallHelper<i32>,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<i8>) {
        BufferedRawMachineAssemblerTester::<i8>::compiler_dtor_20e7f(this)
    }
}

pub static BufferedRawMachineAssemblerTester_i8_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<i8> {
        destroy: BufferedRawMachineAssemblerTester::<i8>::compiler_dtor_20e7f,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<i8>::compiler_dtor_20e7f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<i8>::compiler_Generate_771b8,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<i8> {
    #[inline]
    pub unsafe fn compiler_dtor_20e7f(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_Zone_ptr_106_a800c(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_i8_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
        );
        (*this).return_parameter_index_ = 0;
        let mut p_arr =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_8103f::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_Generate_771b8(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn compiler_Return_Node_ptr_38744(this: *mut Self, input: *mut Node) {
        if MachineTypeForC_i8().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        } else {
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineTypeForC_i8().representation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        }
        RawMachineAssembler::Return(
            &raw mut (*this).base.base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*this).base.base_RawMachineAssembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn compiler_Call_155_af944(this: *mut Self) -> i8 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: i8 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i8>());
        CSignature::VerifyParams((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_27_b67b6(
            this as *mut CallHelper<i32>,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<u8>) {
        BufferedRawMachineAssemblerTester::<u8>::compiler_dtor_045fd(this)
    }
}

pub static BufferedRawMachineAssemblerTester_u8_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<u8> {
        destroy: BufferedRawMachineAssemblerTester::<u8>::compiler_dtor_045fd,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<u8>::compiler_dtor_045fd(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<u8>::compiler_Generate_15d28,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<u8> {
    #[inline]
    pub unsafe fn compiler_dtor_045fd(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_Zone_ptr_106_22237(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_u8_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
        );
        (*this).return_parameter_index_ = 0;
        let mut p_arr =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_8103f::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_Generate_15d28(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn compiler_Return_Node_ptr_5fa1f(this: *mut Self, input: *mut Node) {
        if MachineTypeForC_u8().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        } else {
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineTypeForC_u8().representation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        }
        RawMachineAssembler::Return(
            &raw mut (*this).base.base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*this).base.base_RawMachineAssembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn compiler_Call_155_2537e(this: *mut Self) -> u8 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: u8 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u8>());
        CSignature::VerifyParams((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_27_b67b6(
            this as *mut CallHelper<i32>,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<u32>) {
        BufferedRawMachineAssemblerTester::<u32>::compiler_dtor_b0db3(this)
    }
}

pub static BufferedRawMachineAssemblerTester_u32_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<u32> {
        destroy: BufferedRawMachineAssemblerTester::<u32>::compiler_dtor_b0db3,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<u32>::compiler_dtor_b0db3(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<u32>::compiler_Generate_dee81,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<u32> {
    #[inline]
    pub unsafe fn compiler_dtor_b0db3(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_Zone_ptr_106_148e3(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_u32_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
        );
        (*this).return_parameter_index_ = 0;
        let mut p_arr =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_8103f::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor_MachineType_7130(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_94bb(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_u32_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_0b6e(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
            p_4,
            p_5,
            p_6,
        );
        (*this).return_parameter_index_ = 4;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 4> { __elems_: [p, p_4, p_5, p_6] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_2039a(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_u32_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
        );
        (*this).return_parameter_index_ = 1;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 1> { __elems_: [p] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_Generate_dee81(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn compiler_Return_Node_ptr_36856(this: *mut Self, input: *mut Node) {
        if MachineTypeForC_u32().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        } else {
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineTypeForC_u32().representation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        }
        RawMachineAssembler::Return(
            &raw mut (*this).base.base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*this).base.base_RawMachineAssembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn compiler_Call_155_74bc8(this: *mut Self) -> u32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: u32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u32>());
        CSignature::VerifyParams((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_27_b67b6(
            this as *mut CallHelper<i32>,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_f64_f64_155_f6f5e(this: *mut Self, mut p: f64) -> u32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: u32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u32>());
        CSignature::VerifyParams_f64((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_f32_f32_155_bb414(this: *mut Self, mut p: f32) -> u32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: u32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u32>());
        CSignature::VerifyParams_f32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_u32_u32_i32_i32(this: *mut Self, mut p: u32, mut p_2: u32, mut p_3: i32, mut p_4: i32) -> u32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: u32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u32>());
        CSignature::VerifyParams_u32_u32_i32_i32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_u32_u32_155_2fcd4(this: *mut Self, mut p: u32) -> u32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: u32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u32>());
        CSignature::VerifyParams_u32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_usize_usize_i32_i32(
        this: *mut Self,
        mut p: usize,
        mut p_2: usize,
        mut p_3: i32,
        mut p_4: i32,
    ) -> u32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: u32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u32>());
        CSignature::VerifyParams_usize_usize_i32_i32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_usize_usize_155_03299(this: *mut Self, mut p: usize) -> u32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: u32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u32>());
        CSignature::VerifyParams_usize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<usize>) {
        BufferedRawMachineAssemblerTester::<usize>::compiler_dtor_76402(this)
    }
}

pub static BufferedRawMachineAssemblerTester_usize_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<usize> {
        destroy: BufferedRawMachineAssemblerTester::<usize>::compiler_dtor_76402,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<usize>::compiler_dtor_76402(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<usize>::compiler_Generate_7ba2e,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<usize> {
    #[inline]
    pub unsafe fn compiler_dtor_76402(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn ctor_MachineType_e5a9(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_94bb(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_usize_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_0b6e(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
            p_4,
            p_5,
            p_6,
        );
        (*this).return_parameter_index_ = 4;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 4> { __elems_: [p, p_4, p_5, p_6] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_da070(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_usize_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
            p,
        );
        (*this).return_parameter_index_ = 1;
        let mut p_arr = __Cr_array_b7f31::<MachineType, 1> { __elems_: [p] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_Generate_7ba2e(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn compiler_Return_Node_ptr_a2816(this: *mut Self, input: *mut Node) {
        if MachineTypeForC_usize().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        } else {
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineTypeForC_usize().representation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        }
        RawMachineAssembler::Return(
            &raw mut (*this).base.base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*this).base.base_RawMachineAssembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn compiler_Call_f64_f64_155_b25cf(this: *mut Self, mut p: f64) -> usize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: usize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<usize>());
        CSignature::VerifyParams_f64((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_f32_f32_155_8cfa2(this: *mut Self, mut p: f32) -> usize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: usize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<usize>());
        CSignature::VerifyParams_f32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_u32_u32_usize_usize(
        this: *mut Self,
        mut p: u32,
        mut p_2: u32,
        mut p_3: usize,
        mut p_4: usize,
    ) -> usize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: usize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<usize>());
        CSignature::VerifyParams_u32_u32_usize_usize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_usize_usize_usize_usize(
        this: *mut Self,
        mut p: usize,
        mut p_2: usize,
        mut p_3: usize,
        mut p_4: usize,
    ) -> usize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: usize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<usize>());
        CSignature::VerifyParams_usize_usize_usize_usize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn compiler_Call_usize_usize_155_68d9c(this: *mut Self, mut p: usize) -> usize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: usize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<usize>());
        CSignature::VerifyParams_usize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<u16>) {
        BufferedRawMachineAssemblerTester::<u16>::compiler_dtor_b1bdd(this)
    }
}

pub static BufferedRawMachineAssemblerTester_u16_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<u16> {
        destroy: BufferedRawMachineAssemblerTester::<u16>::compiler_dtor_b1bdd,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<u16>::compiler_dtor_b1bdd(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<u16>::compiler_Generate_e697c,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<u16> {
    #[inline]
    pub unsafe fn compiler_dtor_b1bdd(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_Zone_ptr_106_dd2e1(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_u16_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
        );
        (*this).return_parameter_index_ = 0;
        let mut p_arr =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_8103f::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_Generate_e697c(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn compiler_Return_Node_ptr_22e22(this: *mut Self, input: *mut Node) {
        if MachineTypeForC_u16().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        } else {
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineTypeForC_u16().representation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        }
        RawMachineAssembler::Return(
            &raw mut (*this).base.base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*this).base.base_RawMachineAssembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn compiler_Call_155_696ad(this: *mut Self) -> u16 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: u16 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u16>());
        CSignature::VerifyParams((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_27_b67b6(
            this as *mut CallHelper<i32>,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<Tagged_HeapObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<Tagged_HeapObject>) {
        BufferedRawMachineAssemblerTester::<Tagged_HeapObject>::compiler_dtor_b9cec(this)
    }
}

pub static BufferedRawMachineAssemblerTester_Tagged_HeapObject_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<Tagged_HeapObject>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<Tagged_HeapObject> {
        destroy: BufferedRawMachineAssemblerTester::<Tagged_HeapObject>::compiler_dtor_b9cec,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<Tagged_HeapObject>::compiler_dtor_b9cec(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<Tagged_HeapObject>::compiler_Generate_2a633,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<Tagged_HeapObject> {
    #[inline]
    pub unsafe fn compiler_dtor_b9cec(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_Zone_ptr_106_68d63(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_Tagged_HeapObject_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
        );
        (*this).return_parameter_index_ = 0;
        let mut p_arr =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_8103f::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_Generate_2a633(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn compiler_Call_155_05a93(this: *mut Self) -> Tagged_HeapObject {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = Tagged_HeapObject::new();
        MemCopy(
            &raw mut return_value as *mut rt::c_void,
            &raw mut zap_data as *const rt::c_void,
            size_of::<Tagged_HeapObject>(),
        );
        CSignature::VerifyParams((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_27_b67b6(
            this as *mut CallHelper<i32>,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<Tagged_Object> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<Tagged_Object>) {
        BufferedRawMachineAssemblerTester::<Tagged_Object>::compiler_dtor_210e5(this)
    }
}

pub static BufferedRawMachineAssemblerTester_Tagged_Object_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<Tagged_Object>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<Tagged_Object> {
        destroy: BufferedRawMachineAssemblerTester::<Tagged_Object>::compiler_dtor_210e5,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<Tagged_Object>::compiler_dtor_210e5(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<Tagged_Object>::compiler_Generate_1daf4,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<Tagged_Object> {
    #[inline]
    pub unsafe fn compiler_dtor_210e5(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_Zone_ptr_106_a4044(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_Tagged_Object_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
        );
        (*this).return_parameter_index_ = 0;
        let mut p_arr =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_8103f::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_Generate_1daf4(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn compiler_Call_155_55c56(this: *mut Self) -> Tagged_Object {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = Tagged_Object::new();
        MemCopy(
            &raw mut return_value as *mut rt::c_void,
            &raw mut zap_data as *const rt::c_void,
            size_of::<Tagged_Object>(),
        );
        CSignature::VerifyParams((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_27_b67b6(
            this as *mut CallHelper<i32>,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<Tagged_Smi> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<Tagged_Smi>) {
        BufferedRawMachineAssemblerTester::<Tagged_Smi>::compiler_dtor_d0670(this)
    }
}

pub static BufferedRawMachineAssemblerTester_Tagged_Smi_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<Tagged_Smi>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<Tagged_Smi> {
        destroy: BufferedRawMachineAssemblerTester::<Tagged_Smi>::compiler_dtor_d0670,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<Tagged_Smi>::compiler_dtor_d0670(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<Tagged_Smi>::compiler_Generate_c693d,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<Tagged_Smi> {
    #[inline]
    pub unsafe fn compiler_dtor_d0670(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_Zone_ptr_106_a2b54(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_Tagged_Smi_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
        );
        (*this).return_parameter_index_ = 0;
        let mut p_arr =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_8103f::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_Generate_c693d(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn compiler_Call_155_efe32(this: *mut Self) -> Tagged_Smi {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = Tagged_Smi::new();
        MemCopy(
            &raw mut return_value as *mut rt::c_void,
            &raw mut zap_data as *const rt::c_void,
            size_of::<Tagged_Smi>(),
        );
        CSignature::VerifyParams((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_27_b67b6(
            this as *mut CallHelper<i32>,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<*mut rt::c_void> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<*mut rt::c_void>) {
        BufferedRawMachineAssemblerTester::<*mut rt::c_void>::compiler_dtor_51d72(this)
    }
}

pub static BufferedRawMachineAssemblerTester_void_ptr_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<*mut rt::c_void>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<*mut rt::c_void> {
        destroy: BufferedRawMachineAssemblerTester::<*mut rt::c_void>::compiler_dtor_51d72,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<*mut rt::c_void>::compiler_dtor_51d72(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<*mut rt::c_void>::compiler_Generate_6fb1f,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<*mut rt::c_void> {
    #[inline]
    pub unsafe fn compiler_dtor_51d72(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_Zone_ptr_106_e5388(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New(
            RawMachineAssemblerTester_i32::zone(this as *mut RawMachineAssemblerTester_i32),
            MachineType::Int32(),
        );
        (*this).return_parameter_index_ = 0;
        let mut p_arr =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_8103f::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn compiler_Generate_6fb1f(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn compiler_Return_Node_ptr_2da3c(this: *mut Self, input: *mut Node) {
        if MachineTypeForC_void_ptr().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        } else {
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineTypeForC_void_ptr().representation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        }
        RawMachineAssembler::Return(
            &raw mut (*this).base.base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*this).base.base_RawMachineAssembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn compiler_Call_155_348c8(this: *mut Self) -> *mut rt::c_void {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = std::ptr::null_mut::<rt::c_void>();
        MemCopy(
            &raw mut return_value as *mut rt::c_void,
            &raw mut zap_data as *const rt::c_void,
            size_of::<*mut rt::c_void>(),
        );
        CSignature::VerifyParams((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::compiler_Call_void_ptr_void_ptr_27_b67b6(
            this as *mut CallHelper<i32>,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl<ReturnType: Copy> BufferedRawMachineAssemblerTester<ReturnType> {
    /// The BufferedRawMachineAssemblerTester does not pass parameters directly
    /// to the constructed IR graph. Instead it passes a pointer to the parameter
    /// to the IR graph, and adds Load nodes to the IR graph to load the
    /// parameters from memory. Thereby it is possible to pass 64 bit parameters
    /// to the IR graph.
    #[inline]
    pub unsafe fn Parameter(this: *mut Self, index: usize) -> *mut Node {
        let _cmp = CmpGTImpl_usize_usize(rt::len(&raw const (*this).parameter_nodes_), index);
        rt::check!(_cmp, V8_Fatal, c"(sizeof(ArraySizeHelper(parameter_nodes_))) > index");
        *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(index)
    }

    #[inline]
    pub unsafe fn compiler_Return_Node_ptr_d5d49(this: *mut Self, input: *mut Node) {
        if MachineTypeForC().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        } else {
            RawMachineAssembler::Store(
                &raw mut (*this).base.base_RawMachineAssembler,
                MachineTypeForC().representation(),
                RawMachineAssembler::Parameter(
                    &raw mut (*this).base.base_RawMachineAssembler,
                    (*this).return_parameter_index_ as usize,
                ),
                input,
                kNoWriteBarrier,
            );
        }
        RawMachineAssembler::Return(
            &raw mut (*this).base.base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*this).base.base_RawMachineAssembler, 1234),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedRawMachineAssemblerTester_void {
    pub base: RawMachineAssemblerTester_void,
    pub test_graph_signature_: *mut CSignature,
    pub parameter_nodes_: [*mut Node; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedRawMachineAssemblerTester_void_vtable {
    pub destroy: unsafe fn(*mut BufferedRawMachineAssemblerTester_void),
    pub delete: unsafe fn(*mut BufferedRawMachineAssemblerTester_void),
    pub Generate: unsafe fn(*mut BufferedRawMachineAssemblerTester_void) -> usize,
}

impl rt::Destroy for BufferedRawMachineAssemblerTester_void {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester_void) {
        BufferedRawMachineAssemblerTester_void::dtor(this)
    }
}

pub static BufferedRawMachineAssemblerTester_void_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_void_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_void_vtable {
        destroy: BufferedRawMachineAssemblerTester_void::dtor,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester_void::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester_void::Generate,
    },
},));

impl BufferedRawMachineAssemblerTester_void {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RawMachineAssemblerTester_void::dtor(this as *mut RawMachineAssemblerTester_void);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester_void::ctor(this as *mut RawMachineAssemblerTester_void, isolate, zone);
        (*this).base.base_CallHelper_void.vptr =
            &raw const BufferedRawMachineAssemblerTester_void_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New(
            RawMachineAssemblerTester_void::zone(this as *mut RawMachineAssemblerTester_void),
            MachineType::None_(),
        );
        let mut p_arr =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_8103f::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor_MachineType_009f(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        RawMachineAssemblerTester_void::ctor_MachineType_2a60(
            this as *mut RawMachineAssemblerTester_void,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_void.vptr =
            &raw const BufferedRawMachineAssemblerTester_void_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_0b6e(
            RawMachineAssemblerTester_void::zone(this as *mut RawMachineAssemblerTester_void),
            MachineType::None_(),
            p,
            p_4,
            p_5,
            p_6,
        );
        let mut p_arr = __Cr_array_b7f31::<MachineType, 4> { __elems_: [p, p_4, p_5, p_6] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor_MachineType_79af(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
    ) {
        RawMachineAssemblerTester_void::ctor_MachineType_4a89(
            this as *mut RawMachineAssemblerTester_void,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_void.vptr =
            &raw const BufferedRawMachineAssemblerTester_void_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_26aa(
            RawMachineAssemblerTester_void::zone(this as *mut RawMachineAssemblerTester_void),
            MachineType::None_(),
            p,
            p_4,
            p_5,
        );
        let mut p_arr = __Cr_array_b7f31::<MachineType, 3> { __elems_: [p, p_4, p_5] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor_MachineType_MachineType(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester_void::ctor_MachineType_MachineType(
            this as *mut RawMachineAssemblerTester_void,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_void.vptr =
            &raw const BufferedRawMachineAssemblerTester_void_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_MachineType(
            RawMachineAssemblerTester_void::zone(this as *mut RawMachineAssemblerTester_void),
            MachineType::None_(),
            p,
            p_4,
        );
        let mut p_arr = __Cr_array_b7f31::<MachineType, 2> { __elems_: [p, p_4] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 2>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor_MachineType(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) {
        RawMachineAssemblerTester_void::ctor_MachineType(
            this as *mut RawMachineAssemblerTester_void,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_void.vptr =
            &raw const BufferedRawMachineAssemblerTester_void_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType(
            RawMachineAssemblerTester_void::zone(this as *mut RawMachineAssemblerTester_void),
            MachineType::None_(),
            p,
        );
        let mut p_arr = __Cr_array_b7f31::<MachineType, 1> { __elems_: [p] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(i) = RawMachineAssembler::Load(
                &raw mut (*this).base.base_RawMachineAssembler,
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut p_arr, i),
                RawMachineAssembler::Parameter(&raw mut (*this).base.base_RawMachineAssembler, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester_void::Generate(this as *mut RawMachineAssemblerTester_void)
    }

    /// The BufferedRawMachineAssemblerTester does not pass parameters directly
    /// to the constructed IR graph. Instead it passes a pointer to the parameter
    /// to the IR graph, and adds Load nodes to the IR graph to load the
    /// parameters from memory. Thereby it is possible to pass 64 bit parameters
    /// to the IR graph.
    #[inline]
    pub unsafe fn Parameter(this: *mut Self, index: usize) -> *mut Node {
        let _cmp = CmpGTImpl_usize_usize(rt::len(&raw const (*this).parameter_nodes_), index);
        rt::check!(_cmp, V8_Fatal, c"(sizeof(ArraySizeHelper(parameter_nodes_))) > index");
        *(&raw mut (*this).parameter_nodes_ as *mut *mut Node).add(index)
    }

    #[inline]
    pub unsafe fn Call(this: *mut Self) {
        CSignature::VerifyParams((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<()>::compiler_Call_27_c819d(this as *mut CallHelper<()>);
    }

    #[inline]
    pub unsafe fn Call_f64(this: *mut Self, mut p: f64) {
        CSignature::VerifyParams_f64((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<()>::compiler_Call_void_ptr_void_ptr_27_ab4e6(
            this as *mut CallHelper<()>,
            &raw mut p as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Call_isize_isize_isize_isize(
        this: *mut Self,
        mut p: isize,
        mut p_2: isize,
        mut p_3: isize,
        mut p_4: isize,
    ) {
        CSignature::VerifyParams_isize_isize_isize_isize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<()>::Call_void_ptr_3bde(
            this as *mut CallHelper<()>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Call_isize_isize_isize(this: *mut Self, mut p: isize, mut p_2: isize, mut p_3: isize) {
        CSignature::VerifyParams_isize_isize_isize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<()>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_27_af372(
            this as *mut CallHelper<()>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Call_isize_isize(this: *mut Self, mut p: isize, mut p_2: isize) {
        CSignature::VerifyParams_isize_isize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<()>::compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_9c923(
            this as *mut CallHelper<()>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
        );
    }
}

pub const CHECK_VALUE: i32 = -1715540530;

/// TODO(titzer): use the C-style calling convention, or any register-based
/// calling convention for binop tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinopTester<CType, const USE_RESULT_BUFFER: bool> {
    pub T: *mut RawMachineAssemblerTester_i32,
    pub param0: *mut Node,
    pub param1: *mut Node,
    pub type_: MachineType,
    pub p0: CType,
    pub p1: CType,
    pub result: CType,
}

impl BinopTester<f64, true> {
    #[inline]
    pub unsafe fn compiler_ctor_RawMachineAssemblerTester_i32_ptr_MachineType_eb7e0(
        this: *mut Self,
        tester: *mut RawMachineAssemblerTester_i32,
        type_: MachineType,
    ) {
        (*this).T = tester;
        (*this).param0 = RawMachineAssembler::LoadFromPointer(
            &raw mut (*(*this).T).base_RawMachineAssembler,
            &raw mut (*this).p0 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).param1 = RawMachineAssembler::LoadFromPointer(
            &raw mut (*(*this).T).base_RawMachineAssembler,
            &raw mut (*this).p1 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).type_ = type_;
        (*this).p0 = 0.0;
        (*this).p1 = 0.0;
        (*this).result = 0.0;
    }
}

impl BinopTester<f32, true> {
    #[inline]
    pub unsafe fn compiler_ctor_RawMachineAssemblerTester_i32_ptr_MachineType_d3494(
        this: *mut Self,
        tester: *mut RawMachineAssemblerTester_i32,
        type_: MachineType,
    ) {
        (*this).T = tester;
        (*this).param0 = RawMachineAssembler::LoadFromPointer(
            &raw mut (*(*this).T).base_RawMachineAssembler,
            &raw mut (*this).p0 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).param1 = RawMachineAssembler::LoadFromPointer(
            &raw mut (*(*this).T).base_RawMachineAssembler,
            &raw mut (*this).p1 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).type_ = type_;
        (*this).p0 = 0.0;
        (*this).p1 = 0.0;
        (*this).result = 0.0;
    }
}

impl BinopTester<i32, false> {
    #[inline]
    pub unsafe fn compiler_ctor_RawMachineAssemblerTester_i32_ptr_MachineType_d6b39(
        this: *mut Self,
        tester: *mut RawMachineAssemblerTester_i32,
        type_: MachineType,
    ) {
        (*this).T = tester;
        (*this).param0 = RawMachineAssembler::LoadFromPointer(
            &raw mut (*(*this).T).base_RawMachineAssembler,
            &raw mut (*this).p0 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).param1 = RawMachineAssembler::LoadFromPointer(
            &raw mut (*(*this).T).base_RawMachineAssembler,
            &raw mut (*this).p1 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).type_ = type_;
        (*this).p0 = 0;
        (*this).p1 = 0;
        (*this).result = 0;
    }

    #[inline]
    pub unsafe fn call_i32(this: *mut Self, a0: i32, a1: i32) -> i32 {
        (*this).p0 = a0;
        (*this).p1 = a1;
        CallHelper::<i32>::compiler_Call_27_e7059((*this).T as *mut CallHelper<i32>)
    }
}

impl BinopTester<isize, false> {
    #[inline]
    pub unsafe fn compiler_ctor_RawMachineAssemblerTester_i32_ptr_MachineType_975e0(
        this: *mut Self,
        tester: *mut RawMachineAssemblerTester_i32,
        type_: MachineType,
    ) {
        (*this).T = tester;
        (*this).param0 = RawMachineAssembler::LoadFromPointer(
            &raw mut (*(*this).T).base_RawMachineAssembler,
            &raw mut (*this).p0 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).param1 = RawMachineAssembler::LoadFromPointer(
            &raw mut (*(*this).T).base_RawMachineAssembler,
            &raw mut (*this).p1 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).type_ = type_;
        (*this).p0 = 0;
        (*this).p1 = 0;
        (*this).result = 0;
    }

    #[inline]
    pub unsafe fn call_isize(this: *mut Self, a0: isize, a1: isize) -> isize {
        (*this).p0 = a0;
        (*this).p1 = a1;
        CallHelper::<i32>::compiler_Call_27_e7059((*this).T as *mut CallHelper<i32>) as isize
    }
}

impl BinopTester<u32, false> {
    #[inline]
    pub unsafe fn compiler_ctor_RawMachineAssemblerTester_i32_ptr_MachineType_242e7(
        this: *mut Self,
        tester: *mut RawMachineAssemblerTester_i32,
        type_: MachineType,
    ) {
        (*this).T = tester;
        (*this).param0 = RawMachineAssembler::LoadFromPointer(
            &raw mut (*(*this).T).base_RawMachineAssembler,
            &raw mut (*this).p0 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).param1 = RawMachineAssembler::LoadFromPointer(
            &raw mut (*(*this).T).base_RawMachineAssembler,
            &raw mut (*this).p1 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).type_ = type_;
        (*this).p0 = 0;
        (*this).p1 = 0;
        (*this).result = 0;
    }
}

impl<CType: Copy> BinopTester<CType, true> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a0: CType, a1: CType) -> CType {
        (*this).p0 = a0;
        (*this).p1 = a1;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            CHECK_VALUE,
            CallHelper::<i32>::compiler_Call_27_e7059((*this).T as *mut CallHelper<i32>),
        );
        rt::check!(_cmp, V8_Fatal, c"CHECK_VALUE == T->Call()");
        (*this).result
    }

    #[inline]
    pub unsafe fn compiler_AddReturn_Node_ptr_76327(this: *mut Self, val: *mut Node) {
        RawMachineAssembler::Store_Node_ptr(
            &raw mut (*(*this).T).base_RawMachineAssembler,
            (*this).type_.representation(),
            RawMachineAssembler::PointerConstant(
                &raw mut (*(*this).T).base_RawMachineAssembler,
                &raw mut (*this).result as *mut rt::c_void,
            ),
            RawMachineAssembler::Int32Constant(&raw mut (*(*this).T).base_RawMachineAssembler, 0),
            val,
            kNoWriteBarrier,
        );
        RawMachineAssembler::Return(
            &raw mut (*(*this).T).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*(*this).T).base_RawMachineAssembler, CHECK_VALUE),
        );
    }
}

impl<CType: Copy> BinopTester<CType, false> {
    #[inline]
    pub unsafe fn compiler_AddReturn_Node_ptr_84721(this: *mut Self, val: *mut Node) {
        RawMachineAssembler::Return(&raw mut (*(*this).T).base_RawMachineAssembler, val);
    }
}

/// A helper class for testing code sequences that take two int parameters and
/// return an int value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32BinopTester {
    pub base: BinopTester<i32, false>,
}

impl Int32BinopTester {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, tester: *mut RawMachineAssemblerTester_i32) {
        BinopTester::<i32, false>::compiler_ctor_RawMachineAssemblerTester_i32_ptr_MachineType_d6b39(
            this as *mut BinopTester<i32, false>,
            tester,
            MachineType::Int32(),
        );
    }
}

/// A helper class for testing code sequences that take two int parameters and
/// return an int value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int64BinopTester {
    pub base: BinopTester<isize, false>,
}

impl Int64BinopTester {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, tester: *mut RawMachineAssemblerTester_i32) {
        BinopTester::<isize, false>::compiler_ctor_RawMachineAssemblerTester_i32_ptr_MachineType_975e0(
            this as *mut BinopTester<isize, false>,
            tester,
            MachineType::Int64(),
        );
    }
}

/// A helper class for testing code sequences that take two uint parameters and
/// return an uint value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint32BinopTester {
    pub base: BinopTester<u32, false>,
}

impl Uint32BinopTester {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, tester: *mut RawMachineAssemblerTester_i32) {
        BinopTester::<u32, false>::compiler_ctor_RawMachineAssemblerTester_i32_ptr_MachineType_242e7(
            this as *mut BinopTester<u32, false>,
            tester,
            MachineType::Uint32(),
        );
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, a0: u32, a1: u32) -> u32 {
        (*this).base.p0 = a0;
        (*this).base.p1 = a1;
        CallHelper::<i32>::compiler_Call_27_e7059((*this).base.T as *mut CallHelper<i32>) as u32
    }
}

/// A helper class for testing code sequences that take two float parameters and
/// return a float value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32BinopTester {
    pub base: BinopTester<f32, true>,
}

impl Float32BinopTester {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, tester: *mut RawMachineAssemblerTester_i32) {
        BinopTester::<f32, true>::compiler_ctor_RawMachineAssemblerTester_i32_ptr_MachineType_d3494(
            this as *mut BinopTester<f32, true>,
            tester,
            MachineType::Float32(),
        );
    }
}

/// A helper class for testing code sequences that take two double parameters and
/// return a double value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64BinopTester {
    pub base: BinopTester<f64, true>,
}

impl Float64BinopTester {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, tester: *mut RawMachineAssemblerTester_i32) {
        BinopTester::<f64, true>::compiler_ctor_RawMachineAssemblerTester_i32_ptr_MachineType_eb7e0(
            this as *mut BinopTester<f64, true>,
            tester,
            MachineType::Float64(),
        );
    }
}

/// A helper class for integer binary operations. Wraps a machine opcode and
/// provides evaluation routines and the operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntBinopWrapper<T> {
    pub opcode: IrOpcode_Value,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> IntBinopWrapper<T> {
    #[inline]
    pub unsafe fn new(op: IrOpcode_Value) -> Self { Self { opcode: op, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn op(self, machine: *mut MachineOperatorBuilder) -> *const Operator {
        match self.opcode {
            IrOpcode::kInt32Add => MachineOperatorBuilder::Int32Add(machine),
            IrOpcode::kInt32Sub => MachineOperatorBuilder::Int32Sub(machine),
            IrOpcode::kInt32Mul => MachineOperatorBuilder::Int32Mul(machine),
            IrOpcode::kWord32And => MachineOperatorBuilder::Word32And(machine),
            IrOpcode::kWord32Or => MachineOperatorBuilder::Word32Or(machine),
            IrOpcode::kWord32Xor => MachineOperatorBuilder::Word32Xor(machine),
            IrOpcode::kInt64Add => MachineOperatorBuilder::Int64Add(machine),
            IrOpcode::kInt64Sub => MachineOperatorBuilder::Int64Sub(machine),
            IrOpcode::kInt64Mul => MachineOperatorBuilder::Int64Mul(machine),
            IrOpcode::kWord64And => MachineOperatorBuilder::Word64And(machine),
            IrOpcode::kWord64Or => MachineOperatorBuilder::Word64Or(machine),
            IrOpcode::kWord64Xor => MachineOperatorBuilder::Word64Xor(machine),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl IntBinopWrapper<u32> {
    #[inline]
    pub unsafe fn eval(self, a: u32, b: u32) -> u32 {
        match self.opcode {
            IrOpcode::kInt32Add | IrOpcode::kInt64Add => a.wrapping_add(b),
            IrOpcode::kInt32Sub | IrOpcode::kInt64Sub => a.wrapping_sub(b),
            IrOpcode::kInt32Mul | IrOpcode::kInt64Mul => a.wrapping_mul(b),
            IrOpcode::kWord32And | IrOpcode::kWord64And => a & b,
            IrOpcode::kWord32Or | IrOpcode::kWord64Or => a | b,
            IrOpcode::kWord32Xor | IrOpcode::kWord64Xor => a ^ b,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl IntBinopWrapper<usize> {
    #[inline]
    pub unsafe fn eval_usize(self, a: usize, b: usize) -> usize {
        match self.opcode {
            IrOpcode::kInt32Add | IrOpcode::kInt64Add => a.wrapping_add(b),
            IrOpcode::kInt32Sub | IrOpcode::kInt64Sub => a.wrapping_sub(b),
            IrOpcode::kInt32Mul | IrOpcode::kInt64Mul => a.wrapping_mul(b),
            IrOpcode::kWord32And | IrOpcode::kWord64And => a & b,
            IrOpcode::kWord32Or | IrOpcode::kWord64Or => a | b,
            IrOpcode::kWord32Xor | IrOpcode::kWord64Xor => a ^ b,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

/// A helper class for testing compares. Wraps a machine opcode and provides
/// evaluation routines and the operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareWrapper {
    pub opcode: IrOpcode_Value,
}

impl CompareWrapper {
    #[inline]
    pub unsafe fn new(op: IrOpcode_Value) -> Self { Self { opcode: op } }

    #[inline]
    pub unsafe fn MakeNode(self, m: *mut RawMachineAssemblerTester_i32, a: *mut Node, b: *mut Node) -> *mut Node {
        RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*m).base_RawMachineAssembler,
            self.op(RawMachineAssembler::machine(&raw mut (*m).base_RawMachineAssembler)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn op(self, machine: *mut MachineOperatorBuilder) -> *const Operator {
        match self.opcode {
            IrOpcode::kWord32Equal => MachineOperatorBuilder::Word32Equal(machine),
            IrOpcode::kInt32LessThan => MachineOperatorBuilder::Int32LessThan(machine),
            IrOpcode::kInt32LessThanOrEqual => MachineOperatorBuilder::Int32LessThanOrEqual(machine),
            IrOpcode::kUint32LessThan => MachineOperatorBuilder::Uint32LessThan(machine),
            IrOpcode::kUint32LessThanOrEqual => MachineOperatorBuilder::Uint32LessThanOrEqual(machine),
            IrOpcode::kWord64Equal => MachineOperatorBuilder::Word64Equal(machine),
            IrOpcode::kInt64LessThan => MachineOperatorBuilder::Int64LessThan(machine),
            IrOpcode::kInt64LessThanOrEqual => MachineOperatorBuilder::Int64LessThanOrEqual(machine),
            IrOpcode::kUint64LessThan => MachineOperatorBuilder::Uint64LessThan(machine),
            IrOpcode::kUint64LessThanOrEqual => MachineOperatorBuilder::Uint64LessThanOrEqual(machine),
            IrOpcode::kFloat64Equal => MachineOperatorBuilder::Float64Equal(machine),
            IrOpcode::kFloat64LessThan => MachineOperatorBuilder::Float64LessThan(machine),
            IrOpcode::kFloat64LessThanOrEqual => MachineOperatorBuilder::Float64LessThanOrEqual(machine),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn Int32Compare(self, a: i32, b: i32) -> bool {
        match self.opcode {
            IrOpcode::kWord32Equal => a == b,
            IrOpcode::kInt32LessThan => a < b,
            IrOpcode::kInt32LessThanOrEqual => a <= b,
            IrOpcode::kUint32LessThan => (a as u32) < b as u32,
            IrOpcode::kUint32LessThanOrEqual => a as u32 <= b as u32,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn Int64Compare(self, a: isize, b: isize) -> bool {
        match self.opcode {
            IrOpcode::kWord64Equal => a == b,
            IrOpcode::kInt64LessThan => a < b,
            IrOpcode::kInt64LessThanOrEqual => a <= b,
            IrOpcode::kUint64LessThan => (a as usize) < b as usize,
            IrOpcode::kUint64LessThanOrEqual => a as usize <= b as usize,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn Float64Compare(self, a: f64, b: f64) -> bool {
        match self.opcode {
            IrOpcode::kFloat64Equal => a == b,
            IrOpcode::kFloat64LessThan => a < b,
            IrOpcode::kFloat64LessThanOrEqual => a <= b,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

/// A small closure class to generate code for a function of two inputs that
/// produces a single output so that it can be used in many different contexts.
/// The {expected()} method should compute the expected output for a given
/// pair of inputs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinopGen_i32_vtable {
    pub gen_: unsafe fn(*mut BinopGen_i32, *mut RawMachineAssemblerTester_i32, *mut Node, *mut Node),
    pub expected: unsafe fn(*mut BinopGen_i32, i32, i32) -> i32,
    pub destroy: unsafe fn(*mut BinopGen_i32),
    pub delete: unsafe fn(*mut BinopGen_i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinopGen_i32 {
    pub vptr: *const rt::Table,
}

pub static BinopGen_i32_VTABLE: rt::Const<(rt::VTable<BinopGen_i32_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BinopGen_i32_vtable {
        gen_: |p0, p1, p2, p3| rt::pure_virtual(),
        expected: |p0, p1, p2| rt::pure_virtual(),
        destroy: BinopGen_i32::dtor,
        delete: |p0| unsafe {
            BinopGen_i32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl BinopGen_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const BinopGen_i32_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// A helper class to generate various combination of input shape combinations
/// and run the generated code to ensure it produces the correct results.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32BinopInputShapeTester {
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub gen_: *mut BinopGen_i32,
    pub input_a: i32,
    pub input_b: i32,
}

impl Int32BinopInputShapeTester {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, zone: *mut Zone, g: *mut BinopGen_i32) -> Self {
        Self { isolate_: isolate, zone_: zone, gen_: g, input_a: 0, input_b: 0 }
    }
}

/// Mostly same as CHECK_EQ() but customized for compressed tagged values.
#[inline]
pub unsafe fn CheckEq_f64(in_value: f64, out_value: f64) {
    let _cmp = CmpEQImpl_f64_f64(in_value, out_value);
    rt::check!(_cmp, V8_Fatal, c"in_value == out_value");
}

#[inline]
pub unsafe fn CheckEq_f32(in_value: f32, out_value: f32) {
    let _cmp = CmpEQImpl_f32_f32(in_value, out_value);
    rt::check!(_cmp, V8_Fatal, c"in_value == out_value");
}

#[inline]
pub unsafe fn CheckEq_i32(in_value: i32, out_value: i32) {
    let _cmp = base_CmpEQImpl_T_T_424_52daf(in_value, out_value);
    rt::check!(_cmp, V8_Fatal, c"in_value == out_value");
}

#[inline]
pub unsafe fn CheckEq_isize(in_value: isize, out_value: isize) {
    let _cmp = CmpEQImpl_isize_isize(in_value, out_value);
    rt::check!(_cmp, V8_Fatal, c"in_value == out_value");
}

#[inline]
pub unsafe fn CheckEq_i16(in_value: i16, out_value: i16) {
    let _cmp = CmpEQImpl_i16_i16(in_value, out_value);
    rt::check!(_cmp, V8_Fatal, c"in_value == out_value");
}

#[inline]
pub unsafe fn CheckEq_i8(in_value: i8, out_value: i8) {
    let _cmp = base_CmpEQImpl_T_T_424_d0d1d(in_value, out_value);
    rt::check!(_cmp, V8_Fatal, c"in_value == out_value");
}

#[inline]
pub unsafe fn CheckEq_u8(in_value: u8, out_value: u8) {
    let _cmp = base_CmpEQImpl_T_T_424_16181(in_value, out_value);
    rt::check!(_cmp, V8_Fatal, c"in_value == out_value");
}

#[inline]
pub unsafe fn CheckEq_u32(in_value: u32, out_value: u32) {
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(in_value, out_value);
    rt::check!(_cmp, V8_Fatal, c"in_value == out_value");
}

#[inline]
pub unsafe fn CheckEq_u16(in_value: u16, out_value: u16) {
    let _cmp = base_CmpEQImpl_T_T_424_eb435(in_value, out_value);
    rt::check!(_cmp, V8_Fatal, c"in_value == out_value");
}

#[inline]
pub unsafe fn CheckEq_void_ptr(in_value: *mut rt::c_void, out_value: *mut rt::c_void) {
    let _cmp = CmpEQImpl_void_ptr_void_ptr(in_value, out_value);
    rt::check!(_cmp, V8_Fatal, c"in_value == out_value");
}

/// Specializations for checking the result of compressing store.
#[inline]
pub unsafe fn CheckEq_Tagged_Object(in_value: Tagged_Object, out_value: Tagged_Object) {
    // Compare only lower 32-bits of the value because tagged load/stores are
    // 32-bit operations anyway.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(in_value.base.ptr() as u32, out_value.base.ptr() as u32);
    rt::check!(_cmp, V8_Fatal, c"static_cast<Tagged_t>(in_value.ptr()) == static_cast<Tagged_t>(out_value.ptr())");
}

#[inline]
pub unsafe fn CheckEq_Tagged_HeapObject(in_value: Tagged_HeapObject, out_value: Tagged_HeapObject) {
    CheckEq_Tagged_Object(
        Tagged_Object::new_TaggedImpl_1_usize(in_value.base),
        Tagged_Object::new_TaggedImpl_1_usize(out_value.base),
    );
}

#[inline]
pub unsafe fn CheckEq_Tagged_Smi(in_value: Tagged_Smi, out_value: Tagged_Smi) {
    CheckEq_Tagged_Object(
        Tagged_Object::new_TaggedImpl_1_usize(in_value.base),
        Tagged_Object::new_TaggedImpl_1_usize(out_value.base),
    );
}
