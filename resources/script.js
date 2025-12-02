(async function () {
    const input = document.getElementById('roomName');
    const btn = document.getElementById('createRoomBtn');
    const msg = document.getElementById('createRoomMsg');
    const list = document.getElementById('roomList');
    const listMsg = document.getElementById('roomListMsg');
    const userBar = document.getElementById('userBar');

    const cardsGrid = document.getElementById('cardsGrid');
    const cardsMsg = document.getElementById('cardsMsg');
    const votesList = document.getElementById('votesList');
    const votesMsg = document.getElementById('votesMsg');
    const clearVotesBtn = document.getElementById('clearVotesBtn');
    const toggleValuesBtn = document.getElementById('toggleValuesBtn');
    const votesActionMsg = document.getElementById('votesActionMsg');
    const wsStatusEl = document.getElementById('wsStatus');

    const LS_KEY = 'pp_user';

    function getUser() {
        try { return JSON.parse(localStorage.getItem(LS_KEY) || 'null'); } catch (_) { return null; }
    }
    function setUser(u) {
        localStorage.setItem(LS_KEY, JSON.stringify(u));
    }
    function clearUser() { localStorage.removeItem(LS_KEY); }

    function renderUserBar() {
        const u = getUser();
        userBar.innerHTML = '';
        if (!u) {
            const label = document.createElement('label');
            label.htmlFor = 'loginName';
            label.textContent = 'Name:';
            const nameInput = document.createElement('input');
            nameInput.id = 'loginName';
            nameInput.placeholder = 'Enter your name';
            const loginBtn = document.createElement('button');
            loginBtn.type = 'button';
            loginBtn.textContent = 'Connect';
            const status = document.createElement('span');
            status.id = 'loginMsg';
            status.className = 'muted';
            status.style.marginLeft = '.5rem';
            loginBtn.addEventListener('click', () => doLogin(nameInput, status));
            nameInput.addEventListener('keydown', (e)=>{ if(e.key==='Enter') doLogin(nameInput, status); });
            userBar.appendChild(label);
            userBar.appendChild(nameInput);
            userBar.appendChild(loginBtn);
            userBar.appendChild(status);
        } else {
            const span = document.createElement('span');
            span.textContent = `${u.name}`;
            const changeBtn = document.createElement('button');
            changeBtn.type = 'button';
            changeBtn.textContent = 'Disconnect';
            changeBtn.style.marginLeft = '.5rem';
            changeBtn.addEventListener('click', () => { clearUser(); renderUserBar(); });
            userBar.appendChild(span);
            userBar.appendChild(changeBtn);
        }
    }

    async function doLogin(nameInput, statusEl) {
        const name = (nameInput.value || '').trim();
        statusEl.style.color = '';
        statusEl.textContent = '';
        if (!name) { statusEl.style.color = '#ef4444'; statusEl.textContent = 'Please enter your name'; return; }
        try {
            const res = await fetch('/api/users', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(name)
            });
            const text = await res.text();
            let data = null; try { data = text ? JSON.parse(text) : null; } catch (_) {}
            if (res.status === 201 && data && data.id) {
                setUser({ id: data.id, name: data.name || name });
                renderUserBar();
                await loadRooms();
                return;
            }
            if (res.status === 409) {
                // User exists: fetch users list and select by name
                const ures = await fetch('/api/users');
                const utext = await ures.text();
                let users = null; try { users = utext ? JSON.parse(utext) : null; } catch (_) {}
                const found = Array.isArray(users) ? users.find(u => u && u.name === name) : null;
                if (found && found.id) {
                    setUser({ id: found.id, name: found.name || name });
                    renderUserBar();
                    await loadRooms();
                    return;
                }
                statusEl.style.color = '#ef4444';
                statusEl.textContent = 'User already exists but could not retrieve it';
            } else {
                statusEl.style.color = '#ef4444';
                statusEl.textContent = (data && data.error) ? data.error : 'Login failed';
            }
        } catch (e) {
            statusEl.style.color = '#ef4444';
            statusEl.textContent = 'Network error during login';
        }
    }

    function fetchWithUser(url, init = {}) {
        const u = getUser();
        const headers = new Headers(init.headers || {});
        if (u && u.id) {
            headers.set('X-User-Id', String(u.id));
            headers.set('X-User-Name', String(u.name || ''));
        }
        return fetch(url, { ...init, headers });
    }

    function renderRooms(rooms) {
        // Clear current list
        list.innerHTML = '';
        if (!Array.isArray(rooms) || rooms.length === 0) {
            listMsg.style.color = '';
            listMsg.textContent = 'No rooms yet. Create the first one!';
            return;
        }
        listMsg.textContent = '';
        for (const r of rooms) {
            const li = document.createElement('li');
            const div = document.createElement('div');
            const name = r && r.name ? r.name : '(unnamed)';
            const id = r && r.id ? r.id : '';

            div.className = 'flex-div';

            // Anchor to open the room page
            const a = document.createElement('a');
            a.href = id ? `/room/${encodeURIComponent(id)}` : '#';
            a.textContent = `${name}`;
            a.className = 'room-name'
            if (!id) a.style.pointerEvents = 'none';

            // Delete button
            const del = document.createElement('button');
            del.type = 'button';
            del.textContent = 'Delete';
            del.className = 'delete-room'
            del.addEventListener('click', async function (e) {
                e.preventDefault();
                e.stopPropagation();
                if (!id) return;
                const confirmMsg = `Delete room "${name}"${id ? ` [${id}]` : ''}?`;
                const ok = window.confirm(confirmMsg);
                if (!ok) return;
                try {
                    const res = await fetch(`/api/room/${encodeURIComponent(id)}`, { method: 'DELETE' });
                    if (res.ok) {
                        // Refresh list after deletion
                        loadRooms();
                    } else {
                        const t = await res.text();
                        let d = null; try { d = t ? JSON.parse(t) : null; } catch (_) {}
                        alert(d && d.error ? d.error : `Failed to delete room (status ${res.status})`);
                    }
                } catch (_) {
                    alert('Network error while deleting room');
                }
            });

            div.appendChild(a);
            div.appendChild(del);
            li.appendChild(div);
            list.appendChild(li);
        }
    }

    async function loadRooms() {
        listMsg.style.color = '';
        listMsg.textContent = 'Loading rooms…';
        try {
            const res = await fetchWithUser('/api/room');
            const text = await res.text();
            let data = null;
            try { data = text ? JSON.parse(text) : null; } catch (_) {}
            if (res.ok) {
                renderRooms(data || []);
            } else {
                listMsg.style.color = '#ef4444';
                const err = data && data.error ? data.error : `Failed to load rooms (status ${res.status})`;
                listMsg.textContent = err;
                list.innerHTML = '';
            }
        } catch (e) {
            listMsg.style.color = '#ef4444';
            listMsg.textContent = 'Network error while loading rooms';
            list.innerHTML = '';
        }
    }

    async function createRoom() {
        msg.textContent = '';
        const name = (input.value || '').trim();
        if (!name) {
            msg.style.color = '#ef4444';
            msg.textContent = 'Please enter a room name';
            return;
        }
        btn.disabled = true;
        try {
            const res = await fetchWithUser('/api/room', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(name)
            });
            const text = await res.text();
            let data = null;
            try { data = text ? JSON.parse(text) : null; } catch (_) {}

            if (res.status === 201) {
                msg.style.color = '#22c55e';
                msg.textContent = 'Room created' + (data && data.name ? `: ${data.name}` : '');
                input.value = '';
                // Refresh room list
                loadRooms();
            } else if (res.status === 409) {
                msg.style.color = '#ef4444';
                const err = data && data.error ? data.error : 'Room already exists';
                msg.textContent = err;
            } else {
                msg.style.color = '#ef4444';
                msg.textContent = 'Failed to create room' + (data && data.error ? `: ${data.error}` : '');
            }
        } catch (e) {
            msg.style.color = '#ef4444';
            msg.textContent = 'Network error while creating room';
        } finally {
            btn.disabled = false;
        }
    }

    btn.addEventListener('click', createRoom);
    input.addEventListener('keydown', function (e) {
        if (e.key === 'Enter') createRoom();
    });
    // Initial auth and load
    renderUserBar();
    if (getUser()) {
        await loadRooms();
    } else {
        listMsg.textContent = 'Please login to view rooms';
    }

    async function doLogin(nameInput, statusEl) {
        const name = (nameInput.value || '').trim();
        statusEl.style.color = '';
        statusEl.textContent = '';
        if (!name) { statusEl.style.color = '#ef4444'; statusEl.textContent = 'Please enter your name'; return; }
        try {
            const res = await fetch('/api/users', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(name) });
            const text = await res.text();
            let data = null; try { data = text ? JSON.parse(text) : null; } catch (_) {}
            if (res.status === 201 && data && data.id) {
                setUser({ id: data.id, name: data.name || name });
                renderUserBar();
                await Promise.all([loadRooms(), loadCards(), loadVotes()]);
                setupWs();
                return;
            }
            if (res.status === 409) {
                const ures = await fetch('/api/users');
                const utext = await ures.text();
                let users = null; try { users = utext ? JSON.parse(utext) : null; } catch (_) {}
                const found = Array.isArray(users) ? users.find(u => u && u.name === name) : null;
                if (found && found.id) {
                    setUser({ id: found.id, name: found.name || name });
                    renderUserBar();
                    await Promise.all([loadRooms(), loadCards(), loadVotes()]);
                    setupWs();
                    return;
                }
                statusEl.style.color = '#ef4444';
                statusEl.textContent = 'User already exists but could not retrieve it';
            } else {
                statusEl.style.color = '#ef4444';
                statusEl.textContent = (data && data.error) ? data.error : 'Login failed';
            }
        } catch (e) {
            statusEl.style.color = '#ef4444';
            statusEl.textContent = 'Network error during login';
        }
    }

    function fetchWithUser(url, init = {}) {
        const u = getUser();
        const headers = new Headers(init.headers || {});
        if (u && u.id) {
            headers.set('X-User-Id', String(u.id));
            headers.set('X-User-Name', String(u.name || ''));
        }
        return fetch(url, { ...init, headers });
    }

    function getRoomIdFromPath() {
        try {
            const parts = (window.location.pathname || '').split('/').filter(Boolean);
            if (parts.length >= 2 && parts[0] === 'room') {
                return decodeURIComponent(parts[1]);
            }
        } catch (_) {}
        return '';
    }

    function renderRooms(rooms) {
        if (!list || !listMsg) return;
        list.innerHTML = '';
        if (!Array.isArray(rooms) || rooms.length === 0) {
            listMsg.style.color = '';
            listMsg.textContent = 'No rooms yet.';
            return;
        }
        listMsg.textContent = '';
        for (const r of rooms) {
            const li = document.createElement('li');
            const name = r && r.name ? r.name : '(unnamed)';
            const id = r && r.id ? r.id : '';
            const votesCount = Array.isArray(r?.votes) ? r.votes.length : 0;
            li.textContent = `${name}` + (id ? ` [${id}]` : '') + ` — votes: ${votesCount}`;
            list.appendChild(li);
        }
    }

    async function loadRooms() {
        if (!listMsg) return;
        listMsg.style.color = '';
        listMsg.textContent = 'Loading rooms…';
        try {
            const res = await fetchWithUser('/api/room');
            const text = await res.text();
            let data = null;
            try { data = text ? JSON.parse(text) : null; } catch (_) {}
            if (res.ok) {
                renderRooms(data || []);
            } else {
                listMsg.style.color = '#ef4444';
                const err = data && data.error ? data.error : `Failed to load rooms (status ${res.status})`;
                listMsg.textContent = err;
                if (list) list.innerHTML = '';
            }
        } catch (e) {
            listMsg.style.color = '#ef4444';
            listMsg.textContent = 'Network error while loading rooms';
            if (list) list.innerHTML = '';
        }
    }

    function renderCards(cards) {
        cardsGrid.innerHTML = '';
        if (!Array.isArray(cards) || cards.length === 0) {
            cardsMsg.style.color = '';
            cardsMsg.textContent = 'No cards available.';
            return;
        }
        cardsMsg.textContent = '';
        for (const c of cards) {
            const chip = document.createElement('button');
            chip.type = 'button';
            chip.className = 'card-chip';
            chip.textContent = c && c.label ? String(c.label) : '?';
            chip.setAttribute('data-id', c && c.id ? String(c.id) : '');
            const value = typeof c?.value === 'number' ? c.value : NaN;
            const isSpecial = typeof value === 'number' && value < 0;
            chip.dataset.special = String(isSpecial);
            chip.addEventListener('click', async () => {
                await sendVote(value, chip);
            });
            cardsGrid.appendChild(chip);
        }
    }

    async function loadCards() {
        cardsMsg.style.color = '';
        cardsMsg.textContent = 'Loading cards…';
        try {
            const res = await fetchWithUser('/api/cards');
            const text = await res.text();
            let data = null;
            try { data = text ? JSON.parse(text) : null; } catch (_) {}
            if (res.ok) {
                renderCards(data || []);
            } else {
                cardsMsg.style.color = '#ef4444';
                const err = data && data.error ? data.error : `Failed to load cards (status ${res.status})`;
                cardsMsg.textContent = err;
                cardsGrid.innerHTML = '';
            }
        } catch (e) {
            cardsMsg.style.color = '#ef4444';
            cardsMsg.textContent = 'Network error while loading cards';
            cardsGrid.innerHTML = '';
        }
    }

    async function sendVote(value, chipEl) {
        const user = getUser();
        if (!user || !user.id) {
            cardsMsg.style.color = '#ef4444';
            cardsMsg.textContent = 'Please login before voting.';
            return;
        }
        const roomId = getRoomIdFromPath();
        if (!roomId) {
            cardsMsg.style.color = '#ef4444';
            cardsMsg.textContent = 'No room id in URL. Open /room/{id}.';
            return;
        }

        const chips = Array.from(cardsGrid.querySelectorAll('button.card-chip'));
        chips.forEach(b => b.disabled = true);
        cardsMsg.style.color = '';
        cardsMsg.textContent = 'Sending vote…';

        try {
            const res = await fetchWithUser(`/api/room/${encodeURIComponent(roomId)}/vote`, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ voter_uuid: String(user.id), value: Number(value) })
            });
            const text = await res.text();
            let data = null; try { data = text ? JSON.parse(text) : null; } catch (_) {}
            if (res.status === 201 || res.status === 200) {
                cardsMsg.style.color = '#22c55e';
                cardsMsg.textContent = 'Vote saved';
                chips.forEach(b => b.classList.remove('is-selected'));
                if (chipEl) chipEl.classList.add('is-selected');
                await loadVotes();
            } else {
                cardsMsg.style.color = '#ef4444';
                cardsMsg.textContent = (data && data.error) ? data.error : `Failed to send vote (status ${res.status})`;
            }
        } catch (e) {
            cardsMsg.style.color = '#ef4444';
            cardsMsg.textContent = 'Network error while sending vote';
        } finally {
            chips.forEach(b => b.disabled = false);
            if (cardsMsg.style.color === 'rgb(34, 197, 94)' || cardsMsg.style.color === '#22c55e') {
                setTimeout(() => {
                    if (cardsMsg.textContent === 'Vote saved') {
                        cardsMsg.textContent = '';
                    }
                }, 1200);
            }
        }
    }

    function formatCardValue(v) {
        if (typeof v !== 'number' || isNaN(v)) return '?';
        if (v < 0) return '?';
        if (Math.abs(v - 0.5) < 1e-6) return '1/2';
        if (Math.abs(v - Math.round(v)) < 1e-6) return String(Math.round(v));
        return String(v);
    }

    function renderVotes(votes, usersById, visible) {
        votesList.innerHTML = '';
        if (!Array.isArray(votes) || votes.length === 0) {
            votesMsg.style.color = '';
            votesMsg.textContent = 'No votes yet.';
            return;
        }
        votesMsg.textContent = '';
        for (const vt of votes) {
            const row = document.createElement('div');
            row.className = 'votes-row';

            const nameEl = document.createElement('div');
            nameEl.className = 'votes-name';
            const uid = vt && vt.voter_uuid ? String(vt.voter_uuid) : '';
            const user = uid && usersById ? usersById[uid] : null;
            nameEl.textContent = user && user.name ? user.name : (uid ? uid : 'Unknown');

            const cardEl = document.createElement('div');
            cardEl.className = 'card-chip';
            const label = formatCardValue(typeof vt?.value === 'number' ? vt.value : NaN);
            cardEl.textContent = visible ? label : '***';

            row.appendChild(nameEl);
            row.appendChild(cardEl);
            votesList.appendChild(row);
        }
    }

    async function loadVotes() {
        votesMsg.style.color = '';
        votesMsg.textContent = 'Loading votes…';
        const roomId = getRoomIdFromPath();
        if (!roomId) {
            votesMsg.textContent = 'Open a room URL like /room/{id} to view votes.';
            votesList.innerHTML = '';
            clearVotesBtn.disabled = true;
            toggleValuesBtn.disabled = true;
            return;
        }
        try {
            const [roomRes, usersRes] = await Promise.all([
                fetchWithUser(`/api/room/${encodeURIComponent(roomId)}`),
                fetchWithUser('/api/users')
            ]);
            const [roomText, usersText] = await Promise.all([roomRes.text(), usersRes.text()]);
            let room = null; let users = null;
            try { room = roomText ? JSON.parse(roomText) : null; } catch (_) {}
            try { users = usersText ? JSON.parse(usersText) : null; } catch (_) {}
            if (!roomRes.ok) {
                votesMsg.style.color = '#ef4444';
                const err = room && room.error ? room.error : `Failed to load room (status ${roomRes.status})`;
                votesMsg.textContent = err;
                votesList.innerHTML = '';
                clearVotesBtn.disabled = true;
                toggleValuesBtn.disabled = true;
                return;
            }
            const byId = {};
            if (Array.isArray(users)) {
                for (const u of users) {
                    if (u && u.id) byId[String(u.id)] = u;
                }
            }
            const votes = Array.isArray(room?.votes) ? room.votes : [];
            const visible = !!room?.visible;
            toggleValuesBtn.textContent = visible ? 'Hide values' : 'Show values';
            clearVotesBtn.disabled = false;
            toggleValuesBtn.disabled = false;
            renderVotes(votes, byId, visible);
        } catch (e) {
            votesMsg.style.color = '#ef4444';
            votesMsg.textContent = 'Network error while loading votes';
            votesList.innerHTML = '';
            clearVotesBtn.disabled = true;
            toggleValuesBtn.disabled = true;
        }
    }

    async function clearAllVotes() {
        votesActionMsg.style.color = '';
        votesActionMsg.textContent = '';
        const roomId = getRoomIdFromPath();
        if (!roomId) { votesActionMsg.style.color = '#ef4444'; votesActionMsg.textContent = 'No room id in URL.'; return; }
        if (!confirm('Clear all votes for this room?')) return;
        clearVotesBtn.disabled = true;
        toggleValuesBtn.disabled = true;
        try {
            const res = await fetchWithUser(`/api/room/${encodeURIComponent(roomId)}/votes`, { method: 'DELETE' });
            const t = await res.text();
            let d = null; try { d = t ? JSON.parse(t) : null; } catch(_) {}
            if (res.ok) {
                votesActionMsg.style.color = '#22c55e';
                votesActionMsg.textContent = 'Votes cleared';
                await loadVotes();
            } else {
                votesActionMsg.style.color = '#ef4444';
                votesActionMsg.textContent = (d && d.error) ? d.error : `Failed to clear votes (status ${res.status})`;
            }
        } catch (_) {
            votesActionMsg.style.color = '#ef4444';
            votesActionMsg.textContent = 'Network error while clearing votes';
        } finally {
            clearVotesBtn.disabled = false;
            toggleValuesBtn.disabled = false;
        }
    }

    async function toggleValues() {
        votesActionMsg.style.color = '';
        votesActionMsg.textContent = '';
        const roomId = getRoomIdFromPath();
        if (!roomId) { votesActionMsg.style.color = '#ef4444'; votesActionMsg.textContent = 'No room id in URL.'; return; }
        clearVotesBtn.disabled = true;
        toggleValuesBtn.disabled = true;
        try {
            const res = await fetchWithUser(`/api/room/${encodeURIComponent(roomId)}/visibility/toggle`, { method: 'POST' });
            const t = await res.text();
            let d = null; try { d = t ? JSON.parse(t) : null; } catch(_) {}
            if (res.ok) {
                const visible = !!(d && d.visible);
                toggleValuesBtn.textContent = visible ? 'Hide values' : 'Show values';
                await loadVotes();
            } else {
                votesActionMsg.style.color = '#ef4444';
                votesActionMsg.textContent = (d && d.error) ? d.error : `Failed to toggle display (status ${res.status})`;
            }
        } catch (_) {
            votesActionMsg.style.color = '#ef4444';
            votesActionMsg.textContent = 'Network error while toggling display';
        } finally {
            clearVotesBtn.disabled = false;
            toggleValuesBtn.disabled = false;
        }
    }

    // Wire buttons
    clearVotesBtn.addEventListener('click', clearAllVotes);
    toggleValuesBtn.addEventListener('click', toggleValues);

    renderUserBar();
    // Shared WebSocket connection with simple reconnect/backoff
    let __pp_ws = null;
    let __pp_ws_retry = 0;
    function setWsStatus(text, color=''){
        if (!wsStatusEl) return;
        wsStatusEl.textContent = text;
        wsStatusEl.style.color = color || '';
    }
    function setupWs() {
        const roomId = getRoomIdFromPath();
        if (!roomId) return;
        const protocol = (location.protocol === 'https:') ? 'wss' : 'ws';
        const url = `${protocol}://${location.host}/ws/room/${encodeURIComponent(roomId)}`;

        if (__pp_ws && (__pp_ws.readyState === WebSocket.OPEN || __pp_ws.readyState === WebSocket.CONNECTING)) {
            return;
        }
        if (__pp_ws) {
            try { __pp_ws.close(); } catch (_) {}
        }

        function connect() {
            console.log('[WS] connecting to', url, 'at', new Date().toISOString());
            setWsStatus('WS: connecting…');
            __pp_ws = new WebSocket(url);
            __pp_ws.onopen = () => {
                __pp_ws_retry = 0;
                console.log('[WS] open', new Date().toISOString());
                setWsStatus('WS: connected', '#22c55e');
            };
            __pp_ws.onmessage = async (ev) => {
                try { console.log('[WS] message', ev.data); } catch (_) {}
                await loadVotes();
            };
            __pp_ws.onclose = (ev) => {
                const delay = Math.min(1000 * Math.pow(2, __pp_ws_retry++), 10000);
                console.warn('[WS] close', { code: ev.code, reason: ev.reason, wasClean: ev.wasClean, retryInMs: delay });
                setWsStatus(`WS: closed — retrying in ${delay}ms`, '#f59e0b');
                setTimeout(connect, delay);
            };
            __pp_ws.onerror = (err) => {
                console.error('[WS] error', err);
                setWsStatus('WS: error — reconnecting…', '#ef4444');
                try { __pp_ws.close(); } catch (_) {}
            };
        }
        connect();
    }

    // Ensure we always attempt to open the WebSocket for this room,
    // even before login. The function is idempotent and guarded.
    setupWs();

    if (getUser()) {
        await Promise.all([loadRooms(), loadCards(), loadVotes()]);
        setupWs();
    } else {
        if (listMsg) listMsg.textContent = 'Please login to view rooms';
        cardsMsg.textContent = 'Please login to view cards';
        votesMsg.textContent = 'Please login to view votes';
        setWsStatus('WS: waiting for login');
    }
})();
