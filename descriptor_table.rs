//! The descriptors that need no code of their own: those of the TFS builtins and of Torque's. They differ only in how many parameters there are, and of which types.
//! Also the names of all. C++ calls these functions from `src/codegen/interface-descriptors.cc`.
use crate::builtin_definitions::*;
use crate::descriptor_definitions::*;
use crate::src::codegen::interface_descriptors::{CallDescriptors_Key, DefaultDescriptor};
use crate::src::codegen::machine_type::MachineType;

// They return one tagged value and take tagged parameters.
macro_rules! of_tfs_builtins {
    ($($kind:ident($($rest:tt)*))*) => { $(of_tfs_builtin!($kind $($rest)*);)* };
}
macro_rules! of_tfs_builtin {
    (TFS $name:ident, NeedsContext($has_context:literal) $(, $parameter:ident)*) => {
        let parameters: &[&str] = &[$(stringify!($parameter)),*];
        DefaultDescriptor::Initialize(descriptor::$name, 1, parameters.len() as i32, $has_context, core::ptr::null());
    };
    ($($other:tt)*) => {};
}

macro_rules! of_torque {
    ($($name:ident $(($results:literal, $has_context:literal, $($type:ident)*))?)*) => {
        $($(
            let types = [$(MachineType::$type()),*];
            DefaultDescriptor::Initialize(descriptor::$name, $results, types.len() as i32 - $results, $has_context, types.as_ptr());
        )?)*
    };
}

pub unsafe fn InitializeDefaults() {
    builtin_list!(of_tfs_builtins);
    descriptor_list!(of_torque);
}

macro_rules! names {
    ($($name:ident $(($($data:tt)*))?)*) => {
        static NAMES: [&str; descriptor::NUMBER_OF_DESCRIPTORS as usize] = [$(concat!(stringify!($name), " Descriptor\0")),*];
    };
}
descriptor_list!(names);

pub unsafe fn DebugName(key: CallDescriptors_Key) -> *const i8 { NAMES[key as usize].as_ptr() as *const i8 }
