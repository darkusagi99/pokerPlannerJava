package com.pokerplanner.models;

import lombok.Data;

@Data
public class WsMessage {
    private String voter_uuid;
    private float value;
    private boolean visibility_toggle;
    private boolean clear_all;
}
