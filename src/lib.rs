use effects::*;
pub mod effects {
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub enum EffectMode {
        Wave {
            angle: Angle,
            rate: Rate,
            brightness: Brightness,
            color: Color,
        },

        Cycle {
            rate: Rate,
            brightness: Brightness,
        },

        Random {
            rate: Rate,
            brightness: Brightness,
        },

        Breathing {
            rate: Rate,
            brightness: Brightness,
        },

        FootPrint {
            rate: Rate,
            brightness: Brightness,
            color: Color,
        },

        Solid {
            brightness: Brightness,
            r: u8,
            g: u8,
            b: u8,
        },

        Spiral {
            direction: bool,
            rate: Rate,
            brightness: Brightness,
        },

        Star {
            rate: Rate,
            brightness: Brightness,
        },

        River {
            brightness: Brightness,
            color: Color,
        },

        Ripples {
            brightness: Brightness,
            color: Color,
        },

        Trigger {
            rate: Rate,
            brightness: Brightness,
            color: Color,
        },

        Discharge {
            rate: Rate,
            brightness: Brightness,
            color: Color,
        },

        SineWave {
            rate: Rate,
            brightness: Brightness,
            color: Color,
        },

        Rain {
            rate: Rate,
            brightness: Brightness,
            color: Color,
        },
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    pub enum Color {
        #[default]
        Multi,
        Single {
            r: u8,
            g: u8,
            b: u8,
        },
    }

    #[repr(u8)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    pub enum Brightness {
        Mode0 = 0x00,
        Mode1 = 0x01,
        Mode2 = 0x02,
        Mode3 = 0x03,
        #[default]
        Mode4 = 0x04,
    }

    #[repr(u8)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    pub enum Angle {
        #[default]
        A0 = 0x00,
        A90 = 0x03,
        A180 = 0x01,
        A270 = 0x02,
    }

    #[repr(u8)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    pub enum Rate {
        Mode1 = 0x05,
        Mode2 = 0x04,
        Mode3 = 0x03,
        #[default]
        Mode4 = 0x02,
        Mode5 = 0x01,
    }

    impl Default for EffectMode {
        fn default() -> Self {
            Self::Wave {
                angle: Angle::default(),
                rate: Rate::default(),
                brightness: Brightness::default(),
                color: Color::default(),
            }
        }
    }
}

pub struct Kbd87bDriver {
    devs: Vec<hidapi::HidDevice>,
}

#[derive(Clone, Copy, Debug)]
pub enum Kbd87bDriverError {
    ApiInit,
    DeviceOpen,
    WriteStartPacket,
    WriteEndPacket,
    WriteDataPacket,
}

impl Kbd87bDriver {
    const VENDOR_ID: u16 = 0x342d;
    const PRODUCT_ID: u16 = 0xe40f;
    const FEATURES_LIST: [u8; 2] = [0x06, 0x01];

    const START_PACKET: [u8; 8] = [0x07, 0x82, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00];

    const END_PACKET: [u8; 8] = [0x07, 0x8b, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

    const DATA_PACKET: [u8; 128] = [
        0x07, 0x02, 0x01, 0x00, 0x00, 0x68, 0x00, 0x00, 0x01, 0xAA, 0x04, 0x04, 0x04, 0x04, 0x04,
        0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02,
        0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x08, 0x08, 0x08, 0x08, 0x08, 0x00, 0x08,
        0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAA,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xff, 0xAA, 0x00, 0xff, 0xff, 0x7f, 0x00, 0x00, 0xff,
        0xAA, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x08, 0x01, 0x05, 0x05, 0x08, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];

    pub fn new() -> Result<Self, Kbd87bDriverError> {
        let api = hidapi::HidApi::new().map_err(|_| Kbd87bDriverError::ApiInit)?;

        let devs: Vec<_> = api
            .device_list()
            .filter(|d| d.vendor_id() == Self::VENDOR_ID && d.product_id() == Self::PRODUCT_ID)
            .filter_map(|d| d.open_device(&api).ok())
            .filter(|d| {
                let mut features = vec![0u8; hidapi::MAX_REPORT_DESCRIPTOR_SIZE];
                let _ = d.get_report_descriptor(&mut features);
                features[0] == Self::FEATURES_LIST[0] && features[1] == Self::FEATURES_LIST[1]
            })
            .collect();

        if devs.is_empty() {
            return Err(Kbd87bDriverError::DeviceOpen);
        }

        Ok(Self { devs })
    }

    pub fn set_effect(&self, color_mode: EffectMode) -> Result<(), Kbd87bDriverError> {
        fn wait() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        let mut data = Self::DATA_PACKET;

        match color_mode {
            EffectMode::Wave {
                angle,
                rate,
                brightness,
                color,
            } => {
                data[10] = brightness as u8;
                data[24] = rate as u8;
                data[52] = angle as u8;

                match color {
                    Color::Multi => data[38] = 0x08,
                    Color::Single { r, g, b } => {
                        data[38] = 0x00;
                        data[59] = r;
                        data[67] = g;
                        data[75] = b;
                    }
                }

                data[9] = 0x00;
            }

            EffectMode::Cycle { rate, brightness } => {
                data[11] = brightness as u8;
                data[25] = rate as u8;
                data[9] = 0x01;
            }

            EffectMode::Random { rate, brightness } => {
                data[12] = brightness as u8;
                data[26] = rate as u8;
                data[9] = 0x02;
            }

            EffectMode::Breathing { rate, brightness } => {
                data[13] = brightness as u8;
                data[27] = rate as u8;
                data[9] = 0x03;
            }

            EffectMode::FootPrint {
                rate,
                brightness,
                color,
            } => {
                data[14] = brightness as u8;
                data[28] = rate as u8;

                match color {
                    Color::Multi => data[42] = 0x08,
                    Color::Single { r, g, b } => {
                        data[42] = 0x00;
                        data[59] = r;
                        data[67] = g;
                        data[75] = b;
                    }
                }

                data[9] = 0x04;
            }

            EffectMode::Solid {
                brightness,
                r,
                g,
                b,
            } => {
                data[15] = brightness as u8;
                data[59] = r;
                data[67] = g;
                data[75] = b;
                data[9] = 0x05;
            }

            EffectMode::Spiral {
                direction,
                rate,
                brightness,
            } => {
                data[16] = brightness as u8;
                data[30] = rate as u8;
                data[84] = direction as u8;
                data[9] = 0x06;
            }

            EffectMode::Star { rate, brightness } => {
                data[17] = brightness as u8;
                data[31] = rate as u8;
                data[9] = 0x07;
            }

            EffectMode::River { brightness, color } => {
                data[18] = brightness as u8;

                match color {
                    Color::Multi => data[46] = 0x08,
                    Color::Single { r, g, b } => {
                        data[46] = 0x00;
                        data[59] = r;
                        data[67] = g;
                        data[75] = b;
                    }
                }

                data[9] = 0x08;
            }

            EffectMode::Ripples { brightness, color } => {
                data[19] = brightness as u8;

                match color {
                    Color::Multi => data[47] = 0x08,
                    Color::Single { r, g, b } => {
                        data[47] = 0x00;
                        data[59] = r;
                        data[67] = g;
                        data[75] = b;
                    }
                }

                data[9] = 0x09;
            }

            EffectMode::Trigger {
                rate,
                brightness,
                color,
            } => {
                data[20] = brightness as u8;
                data[34] = rate as u8;

                match color {
                    Color::Multi => data[48] = 0x08,
                    Color::Single { r, g, b } => {
                        data[48] = 0x00;
                        data[59] = r;
                        data[67] = g;
                        data[75] = b;
                    }
                }

                data[9] = 0x0a;
            }

            EffectMode::Discharge {
                rate,
                brightness,
                color,
            } => {
                data[21] = brightness as u8;
                data[35] = rate as u8;

                match color {
                    Color::Multi => data[49] = 0x08,
                    Color::Single { r, g, b } => {
                        data[49] = 0x00;
                        data[59] = r;
                        data[67] = g;
                        data[75] = b;
                    }
                }

                data[9] = 0x0b;
            }

            EffectMode::SineWave {
                rate,
                brightness,
                color,
            } => {
                data[22] = brightness as u8;
                data[36] = rate as u8;

                match color {
                    Color::Multi => data[50] = 0x08,
                    Color::Single { r, g, b } => {
                        data[50] = 0x00;
                        data[59] = r;
                        data[67] = g;
                        data[75] = b;
                    }
                }

                data[9] = 0x0c;
            }

            EffectMode::Rain {
                rate,
                brightness,
                color,
            } => {
                data[23] = brightness as u8;
                data[37] = rate as u8;

                match color {
                    Color::Multi => data[51] = 0x08,
                    Color::Single { r, g, b } => {
                        data[51] = 0x00;
                        data[59] = r;
                        data[67] = g;
                        data[75] = b;
                    }
                }

                data[9] = 0x0d;
            }
        }

        for dev in self.devs.iter() {
            dev.send_feature_report(&Self::START_PACKET)
                .map_err(|_| Kbd87bDriverError::WriteStartPacket)?;
            wait();

            dev.send_feature_report(&data)
                .map_err(|_| Kbd87bDriverError::WriteDataPacket)?;
            wait();

            dev.send_feature_report(&Self::END_PACKET)
                .map_err(|_| Kbd87bDriverError::WriteEndPacket)?;
            wait();
        }

        Ok(())
    }
}
