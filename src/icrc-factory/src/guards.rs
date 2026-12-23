use candid::Principal;
use ic_cdk::{api::is_controller, caller};

pub fn caller_is_not_anonymous() -> Result<(), String> {
    if caller() == Principal::anonymous() {
        return Err("Update call error. RejectionCode: CanisterReject, Error: Anonymous caller not authorized.".to_string());
    }
    Ok(())
}

pub fn caller_is_controller() -> Result<(), String> {
    if !is_controller(&caller()) {
        return Err("Caller is not a controller.".to_string());
    }
    Ok(())
}
