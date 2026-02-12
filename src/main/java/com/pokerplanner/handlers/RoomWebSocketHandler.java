package com.pokerplanner.handlers;

import com.fasterxml.jackson.databind.ObjectMapper;
import com.pokerplanner.models.Room;
import com.pokerplanner.models.User;
import com.pokerplanner.models.Vote;
import com.pokerplanner.models.WsMessage;
import com.pokerplanner.services.DataStoreService;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.stereotype.Component;
import org.springframework.web.socket.CloseStatus;
import org.springframework.web.socket.TextMessage;
import org.springframework.web.socket.WebSocketSession;
import org.springframework.web.socket.handler.TextWebSocketHandler;

import java.io.IOException;
import java.util.*;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.CopyOnWriteArrayList;

@Component
public class RoomWebSocketHandler extends TextWebSocketHandler {

    @Autowired
    private DataStoreService db;

    private final ObjectMapper objectMapper = new ObjectMapper();

    // Store sessions per room id
    private final Map<UUID, List<WebSocketSession>> roomSessions = new ConcurrentHashMap<>();

    @Override
    public void afterConnectionEstablished(WebSocketSession session) throws Exception {
        UUID roomId = getRoomId(session);
        roomSessions.computeIfAbsent(roomId, k -> new CopyOnWriteArrayList<>()).add(session);
        
        // Send initial refresh
        sendRoomRefresh(roomId);
    }

    @Override
    public void afterConnectionClosed(WebSocketSession session, CloseStatus status) throws Exception {
        UUID roomId = getRoomId(session);
        List<WebSocketSession> sessions = roomSessions.get(roomId);
        if (sessions != null) {
            sessions.remove(session);
        }
    }

    @Override
    protected void handleTextMessage(WebSocketSession session, TextMessage message) throws Exception {
        UUID roomId = getRoomId(session);
        WsMessage wsMessage = objectMapper.readValue(message.getPayload(), WsMessage.class);

        synchronized (db.getRoomStore()) {
            Optional<Room> roomOpt = db.getRoomStore().stream()
                    .filter(r -> r.getId().equals(roomId))
                    .findFirst();

            if (roomOpt.isPresent()) {
                Room room = roomOpt.get();
                if (wsMessage.getVoter_uuid() != null && !wsMessage.getVoter_uuid().isEmpty()) {
                    UUID voterUuid = UUID.fromString(wsMessage.getVoter_uuid());
                    String voterName = db.getUserStore().stream()
                            .filter(u -> u.getId().equals(voterUuid))
                            .map(User::getName)
                            .findFirst().orElse("");
                    
                    String label = db.getCards().stream()
                            .filter(c -> c.getValue() == wsMessage.getValue())
                            .map(com.pokerplanner.models.Card::getLabel)
                            .findFirst().orElse("");

                    Vote newVote = new Vote(voterUuid, wsMessage.getValue(), label, voterName);
                    
                    // Update or add vote
                    room.getVotes().removeIf(v -> v.getVoter_uuid().equals(voterUuid));
                    room.getVotes().add(newVote);
                    
                } else if (wsMessage.isVisibility_toggle()) {
                    room.setVisible(!room.isVisible());
                } else if (wsMessage.isClear_all()) {
                    room.setVisible(!room.isVisible()); // Rust does this toggle twice or just once? 
                    // Rust: toggle_visibility then clear_votes. So it toggles once.
                    room.getVotes().clear();
                }
                
                sendRoomRefresh(roomId);
            }
        }
    }

    private void sendRoomRefresh(UUID roomId) {
        synchronized (db.getRoomStore()) {
            Optional<Room> roomOpt = db.getRoomStore().stream()
                    .filter(r -> r.getId().equals(roomId))
                    .findFirst();

            if (roomOpt.isPresent()) {
                Room room = roomOpt.get();
                Map<String, Object> refreshMsg = new HashMap<>();
                refreshMsg.put("type", "refresh");
                refreshMsg.put("room", roomId.toString());
                refreshMsg.put("votes", room.getVotes());
                refreshMsg.put("visible", room.isVisible());

                try {
                    String json = objectMapper.writeValueAsString(refreshMsg);
                    TextMessage message = new TextMessage(json);
                    List<WebSocketSession> sessions = roomSessions.get(roomId);
                    if (sessions != null) {
                        for (WebSocketSession session : sessions) {
                            if (session.isOpen()) {
                                session.sendMessage(message);
                            }
                        }
                    }
                } catch (IOException e) {
                    e.printStackTrace();
                }
            }
        }
    }

    private UUID getRoomId(WebSocketSession session) {
        String path = session.getUri().getPath();
        String idStr = path.substring(path.lastIndexOf('/') + 1);
        return UUID.fromString(idStr);
    }
}
