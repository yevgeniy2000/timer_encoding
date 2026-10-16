use super::*;
use crate::timer_configurations::decoding::decode_var_counter;
#[cfg(feature = "encoder")]
use super::encoder::*;
#[cfg(feature = "encoder")]
use crate::timer_configuration::Timer;

#[test]
fn test_empty_buffer() {
    let buffer = [0u8, 0u8, 0u8];
    let configs = TimerConfigurations::new(&buffer).unwrap();
    assert_eq!(configs.total_count().unwrap(), 0);
    assert_eq!(configs.get_position_length(), 1);
    assert!(configs.get(0).is_err());
}

#[cfg(feature = "encoder")]
#[test]
fn test_one_of_each() {
    let mut buffer = [0u8; 100];
    let timers = [
        TimerConfigParams { offset: 1, duration: 0 },
        TimerConfigParams { offset: 2, duration: 10_000_000 },
        TimerConfigParams { offset: 3, duration: 10_000_000_000 },
    ];
    
    let (size, positions) = create_configurations_buffer(&timers, &mut buffer).unwrap();
    let configs = TimerConfigurations::new(&buffer[..size]).unwrap();
    
    assert_eq!(positions, alloc::vec![0, 1, 2]);
    
    // Timer 0: 6-byte
    let res6 = configs.get(0).unwrap();
    assert_eq!(res6.offset(), 1);
    assert_eq!(res6.size(), 6);
    
    // Timer 1: 8-byte
    let res8 = configs.get(1).unwrap();
    assert_eq!(res8.offset(), 2);
    assert_eq!(res8.size(), 8);
    
    // Timer 2: 10-byte
    let res10 = configs.get(2).unwrap();
    assert_eq!(res10.offset(), 3);
    assert_eq!(res10.size(), 10);
    
    assert!(configs.get(3).is_err());
}

#[test]
fn test_large_counters() {
    // Test cases for 254, 255, 256, 510, 511
    // We don't need to fill data for all, just verify the decoding of counters
    
    // Manual buffer for counters: 255, 0 (255), 255, 1 (256), 255, 255, 0 (510)
    let manual_buffer = [255, 0, 255, 1, 255, 255, 0];
    let (c1, b1) = decode_var_counter(&manual_buffer[0..]).unwrap();
    assert_eq!(c1, 255);
    assert_eq!(b1, 2);
    
    let (c2, b2) = decode_var_counter(&manual_buffer[2..]).unwrap();
    assert_eq!(c2, 256);
    assert_eq!(b2, 2);
    
    let (c3, b3) = decode_var_counter(&manual_buffer[4..]).unwrap();
    assert_eq!(c3, 510);
    assert_eq!(b3, 3);
}

#[cfg(feature = "encoder")]
#[test]
fn test_boundary_access() {
    let mut buffer = [0u8; 200];
    let timers = [
        TimerConfigParams { offset: 10, duration: 0 }, 
        TimerConfigParams { offset: 11, duration: 0 },
        TimerConfigParams { offset: 20, duration: 0 },
        TimerConfigParams { offset: 30, duration: 0 }, 
        TimerConfigParams { offset: 31, duration: 0 },
    ];
    
    let (size, _) = create_configurations_buffer(&timers, &mut buffer).unwrap();
    let configs = TimerConfigurations::new(&buffer[..size]).unwrap();
    assert_eq!(configs.get(0).unwrap().offset(), 10);
    assert_eq!(configs.get(1).unwrap().offset(), 11);
    assert_eq!(configs.get(2).unwrap().offset(), 20);
    assert_eq!(configs.get(3).unwrap().offset(), 30);
    assert_eq!(configs.get(4).unwrap().offset(), 31);
    
    for i in 0..5 {
        assert_eq!(configs.get(i).unwrap().size(), 6);
    }
}

#[cfg(feature = "encoder")]
#[test]
fn test_modulo_logic() {
    let mut buffer = [0u8; 100];
    let timers = [
        TimerConfigParams { offset: 150, duration: 100 },   // 150 % 100 = 50
        TimerConfigParams { offset: -150, duration: 100 },  // -150 % 100 = -50
        TimerConfigParams { offset: 150, duration: -100 },  // 150 % |-100| = 50
        TimerConfigParams { offset: -150, duration: -100 }, // -150 % |-100| = -50
    ];
    
    let (size, _) = create_configurations_buffer(&timers, &mut buffer).unwrap();
    let configs = TimerConfigurations::new(&buffer[..size]).unwrap();
    assert_eq!(configs.get(1).unwrap().offset(), -50);
    assert_eq!(configs.get(2).unwrap().offset(), 50);
    assert_eq!(configs.get(3).unwrap().offset(), -50);
}

#[test]
fn test_invalid_buffer() {
    // Truncated counter
    let buffer = [255, 255]; 
    assert!(TimerConfigurations::new(&buffer).is_err());
}

#[cfg(feature = "encoder")]
#[test]
fn test_truncated_data() {
    // Truncated data
    let mut buffer = [0u8; 10];
    let timers = [TimerConfigParams { offset: 1, duration: 0 }];
    let (size, _) = create_configurations_buffer(&timers, &mut buffer).unwrap();
    assert!(TimerConfigurations::new(&buffer[..size-1]).is_err());
}

#[cfg(feature = "encoder")]
#[test]
fn test_equivalent_timers() {
    let mut buffer = [0u8; 100];
    let timers = [
        TimerConfigParams { offset: 150, duration: 100 },   // 50 % 100
        TimerConfigParams { offset: 250, duration: 100 },   // 50 % 100 (Equivalent)
        TimerConfigParams { offset: 10, duration: 0 },      // Clock 10
        TimerConfigParams { offset: 10, duration: 0 },      // Clock 10 (Equivalent)
        TimerConfigParams { offset: 50, duration: 100 },    // 50 % 100 (Equivalent)
    ];
    
    let (size, positions) = create_configurations_buffer(&timers, &mut buffer).unwrap();
    let configs = TimerConfigurations::new(&buffer[..size]).unwrap();
    
    // Only 2 unique timers should be stored
    assert_eq!(configs.total_count().unwrap(), 2);
    
    // Check mapping
    assert_eq!(positions.len(), 5);
    assert_eq!(positions[0], positions[1]);
    assert_eq!(positions[0], positions[4]);
    assert_eq!(positions[2], positions[3]);
    assert_ne!(positions[0], positions[2]);
    
    // Verify stored values
    let t0 = configs.get(positions[0]).unwrap();
    assert_eq!(t0.offset(), 50);
    assert_eq!(t0.duration(), 100);
    
    let t1 = configs.get(positions[2]).unwrap();
    assert_eq!(t1.offset(), 10);
    assert_eq!(t1.duration(), 0);
}

#[test]
fn test_position_length() {
    let buffer = [0, 0, 0];
    let configs = TimerConfigurations::new(&buffer).unwrap();
    assert_eq!(configs.get_position_length(), 1); // 0 >> 8 + 1 = 1
    
    // To test > 255, we need a buffer that claims to have many timers.
    // We can simulate this without full data if we don't call new() or if we use a mock.
    // Or just test the logic directly.
}

#[test]
fn test_total_count_overflow() {
    // Simulate a buffer that claims to have many timers but is too small
    let buffer = [255, 255, 255, 0, 0, 0]; // count6 = 765
    let res = TimerConfigurations::new(&buffer);
    assert!(matches!(res, Err(TimerConfigurationsError::InconsistentLength)));
}
