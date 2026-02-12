package com.pokerplanner.models;

import lombok.AllArgsConstructor;
import lombok.Data;
import lombok.NoArgsConstructor;
import java.util.UUID;
import java.util.List;

@Data
@AllArgsConstructor
@NoArgsConstructor
public class Room {
    private UUID id;
    private String name;
    private boolean visible;
    private List<Vote> votes;
}
