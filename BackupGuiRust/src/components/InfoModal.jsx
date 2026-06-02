// src/components/InfoModal.jsx

import React from 'react';
import { Modal, Button } from 'react-bootstrap';

const InfoModal = ({ show, handleClose, language }) => {
    // Testo localizzato per l'inglese e l'italiano
    const content = {
        EN: {
            title: 'Configuration Guide',
            introS: 'Editing the settings:',
            stepsS: {
                'Sources': 'Select files/folders you want to back up.',
                'Categories': 'Choose file categories for each directory.',
                'Customization': 'Choose the extensions you want to include/exclude (write \'No_ext\' for files without extension) and the files/sub-folders (relative paths) you want to skip, as comma separated lists.',
                'Destination': 'Choose the backup destination (optional). If not set, the external drive with the most available space at backup time will be taken as default destination. If the drive\'s storage gets full, you will be prompted to insert a new drive.'
            },
            introP: 'Backup procedure activation:',
            stepsP: {
                'Activation': 'Move the mouse along the edges of the screen clockwise, starting from the top left corner, making a rectangle shape.',
                'Confirmation': 'Do it again but counter-clockwise to confirm the procedure and start the backup.',
                'Destination': 'If no destination was specified nor no external drive is found, the program will wait for an external drive; press \'Ctrl\' to conferm insertion and resume, \'Esc\' to exit. The same holds if the destination\'s storage gets full.',
                'Output': 'When the backup is complete, an overall log file \'backup.log\' will be added to the root folder \'_Emergency_Backup_\' and a log \'_backup_paths_log.json\' will be added to each source with the details of each file/subfolder.',
                'NB': 'During the activation and backup procedures, a voice will guide you and inform you of the outcome. If possible, keep the sound on!'
            },
            conclusion: 'Provided by: FedericoMorro, RedbHarry, manarrre, RedonKarakaci (GitHub)',
            close: 'Close'
        },
        IT: {
            title: 'Guida alla Configurazione',
            introS: 'Modificare le impostazioni:',
            stepsS: {
                'Sorgenti': 'Selezionare file/cartelle di cui vuoi fare il backup.',
                'Categorie': 'Selezionare le categorie di file per ciascuna cartella.',
                'Personalizzazione': 'Scrivere le estensioni desiderate/indesiderate (scrivi \'No_ext\' per file senza estensione) e file/sotto-cartelle (percorsi relativi) che vorresti saltare, come liste di elementi separati da virgola.',
                'Destinazione': 'Selezionare la destinazione del backup (opzionale). Se non impostato, il drive esterno con maggior spazio disponibile al momento del backup verrà scelto come destinazione di default. Se lo spazio del drive dovesse esaurirsi, verrà chiesto di inserire una nuova unità.'
            },
            introP: 'Attivare la procedura di backup:',
            stepsP: {
                'Attivazione': 'Muovere il mouse lungo i bordi dello schermo in senso orario, partendo dall\'angolo in alto a sinistra, completando un rettangolo.',
                'Conferma': 'Ripetere il percorso in senso antiorario per confermare la procedura ed avviare il backup.',
                'Destinazione': 'Se non è stata specificata nessuna destinazione e non è stato trovato nessun drive esterno, il programma attenderà un drive esterno; premere `Ctrl` per confermarne l\'inserimento e ripartire, `Esc` per uscire. Lo stesso avverrà se lo spazio nella destinazione dovesse esaurirsi.',
                'Output': 'Al termine del backup verrà aggiunto un file di log generale \'backup.log\' nella root folder \'_Emergency_Backup_\' ed un log \'_backup_paths_log.json\' in ciascuna source con i dettagli di ciascun file/sotto-cartella.',
                'NB': 'Durante le procedure di attivazione ed di backup, una voce ti guiderà e comunicherà l\'esito. Se possibile, mantenere l\'audio attivo!'
            },
            conclusion: 'Sviluppato da: FedericoMorro, RedbHarry, manarrre, RedonKarakaci (GitHub)',
            close: 'Chiudi'
        }
    };

    // Seleziona il contenuto in base alla lingua
    const { title, introS, stepsS, introP, stepsP, conclusion, close } = content[language] || content.EN;
    const css = `
    ol {
        font-weight: bold;
    }
    
    ol li span {
        font-weight: normal;
    }
`
    return (
        <Modal show={show} onHide={handleClose}>
            <Modal.Header closeButton>
                <Modal.Title>{title}</Modal.Title>
            </Modal.Header>
            <Modal.Body>
                <style>{css}</style>
                <h4>{introS}</h4>
                <ul>
                    { Object.entries(stepsS).map(([key, val]) => (
                        <li key={key}><b>{key}</b>: {val}</li>
                    ))}
                </ul>
                <h4>{introP}</h4>
                <ol>
                    { Object.entries(stepsP).map(([key, val]) => (
                        <li key={key}>{key}: <span>{val}</span></li>
                    ))}
                </ol>
                <p>{conclusion}</p>
            </Modal.Body>
            <Modal.Footer>
                <Button variant="danger" onClick={handleClose}>
                    {close}
                </Button>
            </Modal.Footer>
        </Modal>
    );
};

export default InfoModal;
