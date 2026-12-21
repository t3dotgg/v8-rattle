//! What V8 knows about each builtin, from the lists in `builtin_definitions.rs`. C++ has these functions in `src/builtins/builtin-table.h`.
use crate::builtin_definitions::*;
use crate::descriptor_definitions::descriptor;
use crate::src::builtins::builtins::{Builtin, Builtins, Builtins_Kind, CppBuiltin};
use crate::src::codegen::interface_descriptors::CallDescriptors_Key;
use crate::src::common::globals;
use crate::src::execution::isolate::Isolate;
use crate::src::interpreter::bytecodes::Bytecode;

struct Metadata {
    /// Its function's name in C++, if it has one: "Builtin_ArrayAt". It ends with a zero, for C++.
    function_name: &'static str,
    kind: Builtins_Kind,
    data: Data,
}

/// What a builtin has besides its name depends on its kind.
enum Data {
    /// CPP: the function, and how many parameters it has.
    Cpp(unsafe fn(i32, *mut usize, *mut Isolate) -> usize, i32),
    /// TFJ: how many parameters it has.
    JavaScript(i32),
    /// TFC, TFS, TFH and ASM: how it is called.
    Descriptor(CallDescriptors_Key),
    /// BCH: the bytecode, and the scale of its operands.
    Handler(u8, u8),
}

// The lists say how many parameters there are with these words.
const kDontAdaptArgumentsSentinel: i32 = globals::kDontAdaptArgumentsSentinel as i32;
const kJSArgcReceiverSlots: i32 = globals::kJSArgcReceiverSlots as i32;
const fn JSParameterCount(without_receiver: i32) -> i32 { without_receiver + kJSArgcReceiverSlots }

macro_rules! data {
    (CPP $name:ident, $count:expr) => {
        Data::Cpp(CppBuiltin::$name, $count)
    };
    (TFJ $name:ident, $count:expr $(, $parameter:ident)*) => {
        Data::JavaScript($count)
    };
    (TFS $name:ident, $($rest:tt)*) => {
        Data::Descriptor(descriptor::$name)
    };
    (BCH $name:ident, $scale:expr, $bytecode:expr) => {
        Data::Handler($bytecode, $scale)
    };
    ($kind:ident $name:ident, $descriptor:ident) => {
        Data::Descriptor(descriptor::$descriptor)
    };
}

// Not just `table`: Rattle knows macros by name alone, and would take `rt::table!` for one that writes an item, too (tools/profile/names.py).
macro_rules! table_of_builtins {
    ($($kind:ident($name:ident $($rest:tt)*))*) => {
        static TABLE: rt::Const<[Metadata; COUNT as usize]> = rt::Const::new([
            $(Metadata { function_name: concat!("Builtin_", stringify!($name), "\0"), kind: Builtins::$kind, data: data!($kind $name $($rest)*) },)*
        ]);
    };
}
builtin_list!(table_of_builtins);

fn metadata(builtin: Builtin) -> &'static Metadata { &TABLE.0[builtin as usize] }

pub unsafe fn Name(builtin: Builtin) -> *const i8 {
    metadata(builtin).function_name["Builtin_".len()..].as_ptr() as *const i8
}

/// What the table of external references calls a CPP builtin.
pub unsafe fn ReferenceName(builtin: Builtin) -> *const i8 { metadata(builtin).function_name.as_ptr() as *const i8 }

pub unsafe fn KindOf(builtin: Builtin) -> Builtins_Kind { metadata(builtin).kind }

pub unsafe fn ParameterCount(builtin: Builtin) -> i32 {
    match metadata(builtin).data {
        Data::Cpp(_, count) | Data::JavaScript(count) => count,
        _ => unreachable!(),
    }
}

pub unsafe fn CppEntry(builtin: Builtin) -> usize {
    match metadata(builtin).data {
        Data::Cpp(function, _) => rt::fn_address(Some(function)),
        _ => unreachable!(),
    }
}

pub unsafe fn Descriptor(builtin: Builtin) -> CallDescriptors_Key {
    match metadata(builtin).data {
        Data::Descriptor(key) => key,
        _ => unreachable!(),
    }
}

pub unsafe fn BytecodeOf(builtin: Builtin) -> Bytecode {
    match metadata(builtin).data {
        // `Bytecode` is an enum with `cpp2rt --style enums`, and without it another name of this number.
        Data::Handler(bytecode, _) => std::mem::transmute(bytecode),
        _ => unreachable!(),
    }
}

pub unsafe fn OperandScaleOf(builtin: Builtin) -> u8 {
    match metadata(builtin).data {
        Data::Handler(_, scale) => scale,
        _ => unreachable!(),
    }
}

macro_rules! is_temporal {
    ($($kind:ident($name:ident $($rest:tt)*))*) => {
        pub unsafe fn IsTemporal(builtin: Builtin) -> bool { matches!(builtin, $(builtin::$name)|*) }
    };
}
temporal_list! { [is_temporal] }
