//! End-to-end simulated transport test.

use pqforge_hal_core::descriptor::{Descriptor, FLAG_LAST, IoRange, Opcode};
use pqforge_hal_transport::sim::SimTransport;
use pqforge_hal_transport::{HostClient, Result};

#[test]
fn host_client_roundtrips_descriptors_through_the_simulated_accelerator() -> Result<()> {
    let transport = SimTransport::new()?;
    let mut client = HostClient::new(transport);

    let input = b"pqforge";
    client
        .transport_mut()
        .accelerator_mut()
        .write_shared_io(0, input)?;

    let descriptor = Descriptor::new(
        1,
        Opcode::Sha3_256,
        FLAG_LAST,
        IoRange::new(0, input.len() as u32)?,
        IoRange::new(4096, input.len() as u32)?,
        0,
    )?;
    let completion = client.submit(&descriptor)?;
    assert!(completion.succeeded());
    assert_eq!(completion.sequence(), 1);
    assert_eq!(completion.output_len(), input.len() as u32);

    let mut output = [0_u8; 7];
    client
        .transport_mut()
        .accelerator()
        .read_shared_io(4096, &mut output)?;
    assert_ne!(
        output, *input,
        "the simulated transform must produce output"
    );
    Ok(())
}

#[test]
fn host_client_reports_device_errors() -> Result<()> {
    let transport = SimTransport::new()?;
    let mut client = HostClient::new(transport);
    client.transport_mut().accelerator_mut().inject_fault();

    let descriptor = Descriptor::new(
        1,
        Opcode::Sha3_256,
        FLAG_LAST,
        IoRange::new(0, 4)?,
        IoRange::new(0, 4)?,
        0,
    )?;
    assert!(client.submit(&descriptor).is_err());
    Ok(())
}

#[test]
fn key_handle_requires_a_loaded_key() -> Result<()> {
    let transport = SimTransport::new()?;
    let mut client = HostClient::new(transport);
    let descriptor = Descriptor::new(
        1,
        Opcode::Sha3_256,
        FLAG_LAST,
        IoRange::new(0, 4)?,
        IoRange::new(0, 4)?,
        1,
    )?;
    assert!(client.submit(&descriptor).is_err());

    client
        .transport_mut()
        .accelerator_mut()
        .load_key(&[0x42; 32])?;
    let descriptor = Descriptor::new(
        2,
        Opcode::Sha3_256,
        FLAG_LAST,
        IoRange::new(0, 4)?,
        IoRange::new(0, 4)?,
        1,
    )?;
    assert!(client.submit(&descriptor)?.succeeded());
    Ok(())
}
