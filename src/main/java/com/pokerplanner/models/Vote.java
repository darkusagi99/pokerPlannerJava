package com.pokerplanner.models;

import lombok.AllArgsConstructor;
import lombok.Data;
import lombok.NoArgsConstructor;
import java.util.UUID;

@Data
@AllArgsConstructor
@NoArgsConstructor
public class Vote {
    private UUID voter_uuid;
    private float value;
    private String label;
    private String voter_name;
}
